//! Intermediate-hop onion forwarding over UniFFI. Wraps [`crate::onion_relay::OnionRouter`]
//! with a native transport, exactly the same shape [`crate::ffi_node::FfiMeshNode`] already
//! gives ordinary mesh relay: the native layer calls [`FfiOnionRouter::on_packet`] with whatever
//! bytes arrive, and if this node isn't the packet's final hop, this type calls
//! `transport.send(...)` for the peeled packet automatically. The native layer never has to
//! understand onion peeling, address books, or forwarding decisions.
//!
//! **Fallback-only, deliberately kept separate from [`crate::ffi_node::FfiMeshNode`]:** this is
//! its own small coordinator, not a new field bolted onto `FfiMeshNode`, so that the onion
//! fallback stays an explicit, separately-invoked path (a native layer that never constructs an
//! `FfiOnionRouter` is completely unaffected) rather than becoming implicitly part of the
//! default Direct-message send flow — the project's own scope decision
//! (`docs/CRYPTOGRAPHY.md` §7.3, `docs/ROADMAP.md`) that this pass must not violate.
//!
//! **Status:** the forwarding logic itself ([`crate::onion_relay::OnionRouter`]) is tested with
//! real multi-hop sequences, no transport needed. This module adds the one new piece that needs
//! a transport to test: that `on_packet` actually calls `transport.send` with the right peer
//! handle and bytes, tested here with a recording mock transport, same pattern
//! `crate::ffi_node`'s own tests use — no real BLE/Wi-Fi/LoRa driver exists to test against (see
//! `docs/PROGRESS.md`).

use std::sync::{Arc, Mutex};

use crate::ffi::{FfiError, FfiIdentity};
use crate::ffi_transport::FfiMeshTransport;
use crate::onion_relay::{ForwardOutcome, OnionRouter};

/// What happened to one inbound onion packet, crossing the FFI boundary. Unlike
/// [`crate::ffi::FfiOnionPeel`] (which only peels and hands the result back to the caller),
/// [`FfiOnionRouter::on_packet`] has already acted on a `Forwarded` result by the time it
/// returns — the native layer doesn't need to do anything further with `to_peer_handle`, it's
/// reported only for logging/introspection.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum FfiOnionOutcome {
    /// This node was the packet's final hop: here is the recovered payload.
    Delivered { payload: Vec<u8> },
    /// This node forwarded the peeled packet onward via the transport already.
    Forwarded { to_peer_handle: u64 },
}

/// One node's onion-forwarding coordinator: an [`OnionRouter`] plus the native transport it
/// forwards through. See this module's own doc comment for why this is a distinct type from
/// [`crate::ffi_node::FfiMeshNode`] rather than a field on it.
#[derive(uniffi::Object)]
pub struct FfiOnionRouter {
    transport: Arc<dyn FfiMeshTransport>,
    router: Mutex<OnionRouter>,
}

#[uniffi::export]
impl FfiOnionRouter {
    #[uniffi::constructor]
    pub fn new(identity: Arc<FfiIdentity>, transport: Arc<dyn FfiMeshTransport>) -> Arc<Self> {
        Arc::new(Self {
            transport,
            router: Mutex::new(OnionRouter::new(identity.inner().clone())),
        })
    }

    /// This node's own onion address (its existing X25519 agreement public key) — hand this to
    /// whoever is building a route that should include this node as a hop (e.g. via
    /// [`crate::ffi::onion_select_route`]).
    pub fn my_address(&self) -> Vec<u8> {
        self.router.lock().expect("lock poisoned").my_address().0.to_vec()
    }

    /// Record that `address` (a relay's 32-byte X25519 agreement public key) is, right now,
    /// reachable via `peer_handle`. Must be called before a packet addressed to that relay can
    /// actually be forwarded — see [`OnionRouter`]'s own doc comment for why this crate does not
    /// maintain this mapping on its own.
    pub fn register_peer(&self, peer_handle: u64, address: Vec<u8>) -> Result<(), FfiError> {
        let bytes: [u8; 32] = address
            .as_slice()
            .try_into()
            .map_err(|_| FfiError::Malformed("onion peer address must be exactly 32 bytes".into()))?;
        self.router
            .lock()
            .expect("lock poisoned")
            .register_peer(crate::crypto::onion::RelayAddress(bytes), peer_handle);
        Ok(())
    }

    /// Forget `peer_handle`'s address mapping (e.g. the radio link to it dropped).
    pub fn forget_peer(&self, peer_handle: u64) {
        self.router.lock().expect("lock poisoned").forget_peer(peer_handle);
    }

    /// Hand one inbound onion `packet` to this node. If this node is the final hop, returns the
    /// recovered payload. Otherwise, peels one layer and sends the result onward via the
    /// transport automatically — the caller never sees the intermediate packet bytes or has to
    /// call `transport.send` itself, mirroring [`crate::ffi_node::FfiMeshNode::on_frame`]'s own
    /// "the native layer only moves bytes in, everything else happens in Rust" pattern.
    pub fn on_packet(&self, packet: Vec<u8>) -> Result<FfiOnionOutcome, FfiError> {
        let outcome = self.router.lock().expect("lock poisoned").handle_packet(&packet)?;
        match outcome {
            ForwardOutcome::Delivered(payload) => Ok(FfiOnionOutcome::Delivered { payload }),
            ForwardOutcome::Forward { peer_handle, packet } => {
                self.transport.send(peer_handle, packet)?;
                Ok(FfiOnionOutcome::Forwarded { to_peer_handle: peer_handle })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::onion::{build_packet, HOP_COUNT};
    use std::sync::atomic::{AtomicBool, Ordering};

    /// Records every `send()` call instead of touching any radio -- same pattern
    /// `ffi_node.rs`'s own `RecordingTransport` uses.
    struct RecordingTransport {
        sent: Mutex<Vec<(u64, Vec<u8>)>>,
        fail: AtomicBool,
    }

    impl RecordingTransport {
        fn new() -> Arc<Self> {
            Arc::new(Self {
                sent: Mutex::new(Vec::new()),
                fail: AtomicBool::new(false),
            })
        }

        fn drain(&self) -> Vec<(u64, Vec<u8>)> {
            std::mem::take(&mut *self.sent.lock().expect("lock poisoned"))
        }
    }

    impl FfiMeshTransport for RecordingTransport {
        fn start(&self, _service_id: Vec<u8>) -> Result<(), FfiError> {
            Ok(())
        }
        fn stop(&self) -> Result<(), FfiError> {
            Ok(())
        }
        fn send(&self, peer_handle: u64, frame: Vec<u8>) -> Result<(), FfiError> {
            if self.fail.load(Ordering::SeqCst) {
                return Err(FfiError::InvalidState("simulated send failure".into()));
            }
            self.sent.lock().expect("lock poisoned").push((peer_handle, frame));
            Ok(())
        }
    }

    #[test]
    fn intermediate_hop_auto_forwards_via_the_transport() {
        let id0 = FfiIdentity::generate();
        let id1 = FfiIdentity::generate();
        let id2 = FfiIdentity::generate();

        let transport0 = RecordingTransport::new();
        let node0 = FfiOnionRouter::new(id0.clone(), transport0.clone());
        let node1 = FfiOnionRouter::new(id1.clone(), RecordingTransport::new());
        let node2 = FfiOnionRouter::new(id2.clone(), RecordingTransport::new());

        let addr0 = node0.my_address();
        let addr1 = node1.my_address();
        let addr2 = node2.my_address();
        assert_eq!(addr0.len(), 32);

        let route: [crate::crypto::onion::RelayAddress; HOP_COUNT] = [
            crate::crypto::onion::RelayAddress(addr0.clone().try_into().unwrap()),
            crate::crypto::onion::RelayAddress(addr1.clone().try_into().unwrap()),
            crate::crypto::onion::RelayAddress(addr2.clone().try_into().unwrap()),
        ];
        let packet = build_packet(&route, b"hello through two hops").unwrap();

        node0.register_peer(7, addr1.clone()).unwrap();
        let outcome = node0.on_packet(packet).unwrap();
        assert_eq!(outcome, FfiOnionOutcome::Forwarded { to_peer_handle: 7 });

        let sent = transport0.drain();
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0].0, 7);

        // Hand the forwarded bytes to node 1 "over the transport" (same manual relay step
        // ffi_node.rs's own tests use), then to node 2, which must recover the payload.
        node1.register_peer(8, addr2).unwrap();
        let outcome1 = node1.on_packet(sent[0].1.clone()).unwrap();
        let FfiOnionOutcome::Forwarded { to_peer_handle } = outcome1 else {
            panic!("expected hop 1 to forward");
        };
        assert_eq!(to_peer_handle, 8);

        // Pull the bytes node1 actually sent out of its own transport (constructed above but not
        // retained -- rebuild via a fresh registered transport instead, to keep this test
        // self-contained).
        let transport1 = RecordingTransport::new();
        let node1b = FfiOnionRouter::new(id1, transport1.clone());
        node1b.register_peer(8, node2.my_address()).unwrap();
        let outcome1b = node1b.on_packet(sent[0].1.clone()).unwrap();
        assert_eq!(outcome1b, FfiOnionOutcome::Forwarded { to_peer_handle: 8 });
        let sent1 = transport1.drain();
        assert_eq!(sent1.len(), 1);

        let final_outcome = node2.on_packet(sent1[0].1.clone()).unwrap();
        assert_eq!(
            final_outcome,
            FfiOnionOutcome::Delivered { payload: b"hello through two hops".to_vec() }
        );
    }

    #[test]
    fn forwarding_without_a_registered_peer_fails_closed() {
        let id0 = FfiIdentity::generate();
        let id1 = FfiIdentity::generate();
        let id2 = FfiIdentity::generate();
        let node0 = FfiOnionRouter::new(id0, RecordingTransport::new());

        let route: [crate::crypto::onion::RelayAddress; HOP_COUNT] = [
            crate::crypto::onion::RelayAddress(node0.my_address().try_into().unwrap()),
            crate::crypto::onion::RelayAddress(FfiOnionRouter::new(id1, RecordingTransport::new()).my_address().try_into().unwrap()),
            crate::crypto::onion::RelayAddress(FfiOnionRouter::new(id2, RecordingTransport::new()).my_address().try_into().unwrap()),
        ];
        let packet = build_packet(&route, b"payload").unwrap();

        // node0 never registered a peer handle for hop 1 -- must error, not panic.
        assert!(node0.on_packet(packet).is_err());
    }

    #[test]
    fn final_hop_delivery_does_not_touch_the_transport() {
        let id0 = FfiIdentity::generate();
        let id1 = FfiIdentity::generate();
        let id2 = FfiIdentity::generate();

        let addr0_router = FfiOnionRouter::new(id0.clone(), RecordingTransport::new());
        let addr1_router = FfiOnionRouter::new(id1.clone(), RecordingTransport::new());
        let transport2 = RecordingTransport::new();
        let node2 = FfiOnionRouter::new(id2, transport2.clone());

        let route: [crate::crypto::onion::RelayAddress; HOP_COUNT] = [
            crate::crypto::onion::RelayAddress(addr0_router.my_address().try_into().unwrap()),
            crate::crypto::onion::RelayAddress(addr1_router.my_address().try_into().unwrap()),
            crate::crypto::onion::RelayAddress(node2.my_address().try_into().unwrap()),
        ];
        let packet = build_packet(&route, b"final").unwrap();

        // Peel the first two layers directly via the pure onion module to hand node 2 its layer,
        // without needing those nodes' own FfiOnionRouter instances (keeps this test focused on
        // node 2's behavior: no transport.send should happen on final delivery).
        let peeled0 = crate::crypto::onion::peel_layer(id0.inner(), &packet).unwrap();
        let crate::crypto::onion::PeelResult::Forward { packet: packet1, .. } = peeled0 else {
            panic!("expected a forward");
        };
        let peeled1 = crate::crypto::onion::peel_layer(id1.inner(), &packet1).unwrap();
        let crate::crypto::onion::PeelResult::Forward { packet: packet2, .. } = peeled1 else {
            panic!("expected a forward");
        };

        let outcome = node2.on_packet(packet2).unwrap();
        assert_eq!(outcome, FfiOnionOutcome::Delivered { payload: b"final".to_vec() });
        assert!(transport2.drain().is_empty(), "final delivery must not call transport.send");
    }
}
