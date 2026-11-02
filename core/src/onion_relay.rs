//! Intermediate-hop forwarding for the Sphinx-style onion-routing fallback
//! (`crate::crypto::onion`, `docs/CRYPTOGRAPHY.md` §7.3). See that module's own doc comment for
//! what the onion packets themselves guarantee and don't; this module is the piece that was
//! still missing when `onion.rs` first landed: what a node that is *not* an onion packet's final
//! hop actually does with it.
//!
//! **Transport-agnostic on purpose**, exactly like [`crate::relay::RelayEngine`]: [`OnionRouter`]
//! only knows about `u64` peer handles and byte packets; it never touches a transport itself.
//! [`OnionRouter::handle_packet`] either hands back the fully-recovered payload (this node is the
//! final hop) or tells the caller which peer handle to forward the peeled packet to next — the
//! caller (a native driver via FFI, see `crate::ffi_onion`, or a test harness) is responsible for
//! actually moving those bytes, same division of labor `ffi_node.rs` already draws for ordinary
//! mesh relay.
//!
//! **Relay-capability signaling, decided and stated plainly:** this module assumes every peer
//! with a known onion [`RelayAddress`] is onion-capable, full stop — no separate
//! capability flag or advertisement mechanism is built. This is honest, not a shortcut: a
//! [`RelayAddress`] *is* a device's existing X25519 agreement key (`crate::crypto::onion`'s own
//! doc comment), the same key every [`crate::identity::Identity`] already publishes for
//! Noise/X3DH, so any peer this crate can address at all already has everything
//! [`crate::crypto::onion::peel_layer`] needs. There is no real-world case in this codebase today
//! of a peer that has an `Identity` but cannot peel an onion layer, so a capability flag would be
//! machinery with nothing to flag.
//!
//! **What this module does NOT do, stated plainly:** it does not maintain its own peer-discovery
//! or topology map. [`OnionRouter::register_peer`] must be told, by the caller, which peer handle
//! currently corresponds to which [`RelayAddress`] (e.g. learned from a prior handshake or
//! identity exchange elsewhere) before a packet addressed to that `RelayAddress` can actually be
//! forwarded; without that registration, [`OnionRouter::handle_packet`] fails closed rather than
//! guessing.

use std::collections::HashMap;

use crate::crypto::onion::{peel_layer, PeelResult, RelayAddress};
use crate::error::{MeshError, Result};
use crate::identity::Identity;

/// What a node should do after handing one inbound onion packet to [`OnionRouter::handle_packet`].
#[derive(Debug, PartialEq, Eq)]
pub enum ForwardOutcome {
    /// This node is the packet's final hop: here is the original payload.
    Delivered(Vec<u8>),
    /// This node is an intermediate hop: forward `packet` to the peer currently registered under
    /// `peer_handle` unchanged (the caller's transport layer must actually send it).
    Forward { peer_handle: u64, packet: Vec<u8> },
}

/// Owns one node's onion identity and its address book (`RelayAddress` -> current peer handle).
/// No transport, no store, no gossip -- just enough state to answer "what do I do with this
/// packet," mirroring [`crate::relay::RelayEngine`]'s own scope discipline.
pub struct OnionRouter {
    identity: Identity,
    /// Which currently-connected peer handle a given onion address is reachable through right
    /// now. Entirely caller-maintained (see this module's own doc comment); empty by default.
    address_book: HashMap<RelayAddress, u64>,
}

impl OnionRouter {
    pub fn new(identity: Identity) -> Self {
        Self {
            identity,
            address_book: HashMap::new(),
        }
    }

    /// This node's own onion address (its existing X25519 agreement public key) — what another
    /// node's route selection should use to name this node as a hop.
    pub fn my_address(&self) -> RelayAddress {
        RelayAddress(*self.identity.public().agreement.as_bytes())
    }

    /// Record that `address` is, right now, reachable via `peer_handle` (e.g. because a radio
    /// link to that peer just came up and its onion address was learned out-of-band). Overwrites
    /// any previous handle registered for the same address.
    pub fn register_peer(&mut self, address: RelayAddress, peer_handle: u64) {
        self.address_book.insert(address, peer_handle);
    }

    /// Forget `peer_handle`'s address mapping (e.g. the radio link to it dropped). A packet
    /// addressed to it afterward fails closed in [`handle_packet`](Self::handle_packet) rather
    /// than being forwarded to a peer that is no longer actually reachable.
    pub fn forget_peer(&mut self, peer_handle: u64) {
        self.address_book.retain(|_, handle| *handle != peer_handle);
    }

    /// Peel exactly one layer off an inbound onion `packet` and decide what happens next.
    /// Fails closed ([`MeshError`]) if the packet doesn't decrypt under this node's identity (the
    /// expected result of a packet simply not being addressed to this node, same as
    /// [`peel_layer`] itself) or, if it is meant to be forwarded, if the next hop's
    /// [`RelayAddress`] has no peer handle currently registered for it (see this module's own
    /// doc comment: this is a real, stated gap, not silently glossed over -- a node cannot
    /// forward to a peer it does not know how to reach).
    pub fn handle_packet(&self, packet: &[u8]) -> Result<ForwardOutcome> {
        match peel_layer(&self.identity, packet)? {
            PeelResult::Final(payload) => Ok(ForwardOutcome::Delivered(payload)),
            PeelResult::Forward { next_hop, packet } => {
                let peer_handle = *self.address_book.get(&next_hop).ok_or(MeshError::Malformed(
                    "onion packet's next hop has no peer handle registered -- cannot forward",
                ))?;
                Ok(ForwardOutcome::Forward { peer_handle, packet })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::onion::{build_packet, select_route, HOP_COUNT};

    struct Hop {
        router: OnionRouter,
        address: RelayAddress,
    }

    fn make_hop() -> Hop {
        let identity = Identity::generate();
        let router = OnionRouter::new(identity);
        let address = router.my_address();
        Hop { router, address }
    }

    #[test]
    fn intermediate_hop_forwards_and_final_hop_delivers_through_real_router_code() {
        // Drives real OnionRouter::handle_packet calls through a scripted multi-hop sequence
        // (mirrors dtn_sim.rs's own "drive real engine code, not a mock" style), rather than
        // re-deriving onion peeling logic in the test itself.
        let mut hop0 = make_hop();
        let mut hop1 = make_hop();
        let hop2 = make_hop(); // final hop / destination

        let route = [hop0.address, hop1.address, hop2.address];
        assert_eq!(route.len(), HOP_COUNT, "this test assumes the crate's fixed hop count is 3");

        let payload = b"a direct message routed through two intermediate onion hops";
        let packet = build_packet(&route, payload).unwrap();

        // Hop 0 is not the final hop: it must learn hop 1's peer handle and forward.
        hop0.router.register_peer(hop1.address, 101);
        let outcome0 = hop0.router.handle_packet(&packet).unwrap();
        let (peer_for_hop1, packet1) = match outcome0 {
            ForwardOutcome::Forward { peer_handle, packet } => (peer_handle, packet),
            ForwardOutcome::Delivered(_) => panic!("hop 0 is not the final hop"),
        };
        assert_eq!(peer_for_hop1, 101);

        // Hop 1 receives packet1 "over the transport" (handed directly here, same as
        // relay.rs's own tests deliver bytes between engines without a real radio) and must
        // itself forward on to hop 2.
        hop1.router.register_peer(hop2.address, 202);
        let outcome1 = hop1.router.handle_packet(&packet1).unwrap();
        let (peer_for_hop2, packet2) = match outcome1 {
            ForwardOutcome::Forward { peer_handle, packet } => (peer_handle, packet),
            ForwardOutcome::Delivered(_) => panic!("hop 1 is not the final hop"),
        };
        assert_eq!(peer_for_hop2, 202);

        // Hop 2 is the destination: must recover the original payload exactly.
        let outcome2 = hop2.router.handle_packet(&packet2).unwrap();
        match outcome2 {
            ForwardOutcome::Delivered(delivered) => assert_eq!(delivered, payload),
            ForwardOutcome::Forward { .. } => panic!("hop 2 is the final hop"),
        }
    }

    #[test]
    fn route_selected_by_select_route_is_actually_forwardable_end_to_end() {
        // End-to-end: select_route picks the hops, build_packet wraps the payload, and the real
        // OnionRouter forwards it exactly HOP_COUNT - 1 times before delivery -- proves the two
        // new pieces (route selection, forwarding) actually compose with the pre-existing
        // packet-construction code, not just with each other in isolation.
        let mut hop0 = make_hop();
        let mut hop1 = make_hop();
        let hop2 = make_hop();
        let extra_candidate = make_hop(); // not actually used by the selected route

        let candidates = [hop0.address, hop1.address, extra_candidate.address];
        let route_vec = select_route(&candidates, hop2.address, HOP_COUNT).unwrap();
        let route: [RelayAddress; HOP_COUNT] = route_vec.try_into().unwrap();
        assert_eq!(route, [hop0.address, hop1.address, hop2.address]);

        let payload = b"end-to-end: selected route, built packet, forwarded twice, delivered";
        let packet = build_packet(&route, payload).unwrap();

        hop0.router.register_peer(hop1.address, 1);
        let packet1 = match hop0.router.handle_packet(&packet).unwrap() {
            ForwardOutcome::Forward { packet, .. } => packet,
            ForwardOutcome::Delivered(_) => panic!("expected a forward"),
        };

        hop1.router.register_peer(hop2.address, 2);
        let packet2 = match hop1.router.handle_packet(&packet1).unwrap() {
            ForwardOutcome::Forward { packet, .. } => packet,
            ForwardOutcome::Delivered(_) => panic!("expected a forward"),
        };

        match hop2.router.handle_packet(&packet2).unwrap() {
            ForwardOutcome::Delivered(delivered) => assert_eq!(delivered, payload),
            ForwardOutcome::Forward { .. } => panic!("expected delivery"),
        }
    }

    #[test]
    fn forwarding_to_an_unregistered_next_hop_fails_closed() {
        let hop0 = make_hop();
        let hop1 = make_hop();
        let hop2 = make_hop();
        let route = [hop0.address, hop1.address, hop2.address];
        let packet = build_packet(&route, b"payload").unwrap();

        // hop0 never registered a peer handle for hop1 -- must fail closed, not panic or guess.
        assert!(hop0.router.handle_packet(&packet).is_err());
    }

    #[test]
    fn a_node_not_on_the_route_cannot_peel_or_forward() {
        let hop0 = make_hop();
        let hop1 = make_hop();
        let hop2 = make_hop();
        let outsider = make_hop();
        let route = [hop0.address, hop1.address, hop2.address];
        let packet = build_packet(&route, b"payload").unwrap();

        assert!(outsider.router.handle_packet(&packet).is_err());
    }

    #[test]
    fn forget_peer_removes_its_address_mapping() {
        let hop0 = make_hop();
        let hop1 = make_hop();
        let hop2 = make_hop();
        let route = [hop0.address, hop1.address, hop2.address];
        let packet = build_packet(&route, b"payload").unwrap();

        let mut router = hop0.router;
        router.register_peer(hop1.address, 55);
        router.forget_peer(55);

        // The radio link to peer 55 dropped before the packet arrived -- must fail closed rather
        // than forward to a stale handle.
        assert!(router.handle_packet(&packet).is_err());
    }
}
