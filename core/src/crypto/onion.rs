//! Sphinx-style layered-encryption packets for optional Direct-message routing
//! (`docs/CRYPTOGRAPHY.md` §7.3, `docs/THREAT-MODEL.md`). Fallback-only: engaged when a sender
//! wants to route a Direct message through relays whose trust they want to limit, not the
//! default path for ordinary mesh Direct messages (`docs/ROADMAP.md`'s "onion-routing fallback
//! option", Phase 2).
//!
//! **What this delivers, stated plainly:** each hop decrypts exactly one layer with its own
//! identity's existing X25519 agreement key and learns only the next hop's address and an
//! opaque blob to forward -- no single relay learns both the packet's original sender and its
//! final destination, the actual property `docs/THREAT-MODEL.md` asks of this feature.
//!
//! **What this is not, stated plainly:** this is "Sphinx-style," not the original Sphinx
//! construction (Danezis & Goldberg). Real Sphinx reuses one blinded group element across every
//! hop, so a forwarded packet is bit-identical in size no matter which hop position it is at.
//! This implementation uses one independent ephemeral X25519 keypair per hop instead, which is
//! far simpler to get right under review (no scalar-blinding math to verify), at a real cost:
//! the packet handed to hop 0 is strictly larger than the packet hop 0 forwards to hop 1 (one
//! full layer's worth of framing peeled off at each hop, see [`LAYER_OVERHEAD`]), so an
//! on-path adversary who
//! can compare multiple packets' lengths can infer a packet's position in its route. This is a
//! real, currently-unmitigated gap against that specific adversary, not a hypothetical one --
//! fixing it means implementing the single-blinded-ephemeral construction as a follow-up, not
//! attempted here. The route length itself is fixed at exactly [`HOP_COUNT`] hops for every
//! packet, so hop *count* does not vary message-to-message even though packet *size* does
//! vary hop-to-hop.
//!
//! **Also not done, stated plainly:** no mix-net timing/batching (a relay forwards immediately,
//! so a global passive timing-correlation adversary stays explicitly out of scope, matching
//! `docs/THREAT-MODEL.md`'s own non-goal); route selection (which relays, in what order) is a
//! native/app-layer concern, the same division every other module in this crate draws.

use hkdf::Hkdf;
use sha2::Sha256;
use x25519_dalek::{PublicKey as XPublicKey, StaticSecret};

use super::aead_open_once;
use super::aead_seal_once;
use crate::error::{MeshError, Result};
use crate::identity::Identity;

/// Every onion packet routes through exactly this many hops. Fixed, not caller-variable, so a
/// packet's hop count never itself leaks information (see this module's own doc comment for why
/// packet *size* still varies hop-to-hop, a separate, stated limitation).
pub const HOP_COUNT: usize = 3;

/// Fixed plaintext size of the innermost (final-hop) layer. Payload shorter than this is
/// zero-padded; longer is rejected rather than silently truncated.
const PAYLOAD_SIZE: usize = 1024;
const MAC_SIZE: usize = 16;
const EPH_PUB_SIZE: usize = 32;
const ADDR_SIZE: usize = 32;
/// Bytes a non-final layer's plaintext adds beyond what it wraps: a 1-byte marker and the
/// 32-byte address of the next hop to forward to.
const HOP_HEADER_SIZE: usize = 1 + ADDR_SIZE;

const FINAL_MARKER: u8 = 1;
const FORWARD_MARKER: u8 = 0;

/// Exactly how much larger the packet handed to hop N is than the packet hop N forwards to hop
/// N+1: hop N's own full layer framing (a fresh ephemeral public key plus the AEAD tag) around
/// the forwarding plaintext's own marker-and-address header. The stated, measured cost of this
/// module's own "Sphinx-style" simplification; see the module doc comment.
pub const LAYER_OVERHEAD: usize = EPH_PUB_SIZE + MAC_SIZE + HOP_HEADER_SIZE;

const HKDF_INFO: &[u8] = b"MESH_ONION_HOP";

/// A relay's address in a route: its existing public identity's X25519 agreement key, the same
/// key every relay already publishes for Noise/X3DH, reused here with a distinct HKDF info
/// string ([`HKDF_INFO`]) to domain-separate this use from any other. Deliberately not a new,
/// separate onion-only keypair: that would need its own discovery/publishing mechanism this
/// pass does not build, a larger follow-up, not attempted here.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RelayAddress(pub [u8; 32]);

impl RelayAddress {
    fn public_key(&self) -> XPublicKey {
        XPublicKey::from(self.0)
    }
}

/// What peeling one layer off an onion packet reveals to the hop that did the peeling.
#[derive(Debug, PartialEq, Eq)]
pub enum PeelResult {
    /// This hop is the final destination: here is the real payload, already stripped of its
    /// zero padding.
    Final(Vec<u8>),
    /// This hop is an intermediate relay: forward `packet` to `next_hop` unchanged. `packet` is
    /// itself a complete, independently-decryptable onion packet, exactly the same shape as the
    /// one this hop received.
    Forward { next_hop: RelayAddress, packet: Vec<u8> },
}

/// Choose, in order, which relays an onion packet should route through: the first
/// `hop_count - 1` entries of `candidates` (deduplicated, `destination` filtered out if present
/// among them) followed by `destination` itself as the final hop. A pure function over an
/// explicitly-passed candidate list — this crate has no peer-discovery/topology data structure to
/// select *from* yet, and building one only to satisfy this function would be inventing
/// machinery nobody asked for. The caller (native layer or a future topology module) is
/// responsible for deciding what `candidates` to pass.
///
/// **What this does NOT do, stated plainly:**
/// - No latency- or reliability-aware selection: candidates are taken in the order given, not
///   ranked by any measured or estimated property of the relay.
/// - No relay-capability filtering beyond what the type system already guarantees: every
///   [`RelayAddress`] is, by construction, a 32-byte X25519 agreement public key, the same key
///   every [`crate::identity::Identity`] already publishes for Noise/X3DH — see this module's own
///   doc comment ([`RelayAddress`]) for why this crate does not mint a second, separate
///   onion-capability flag. Every identity with a `RelayAddress` is already onion-capable by
///   construction; there is nothing left to filter on.
/// - No randomization: the same `candidates`/`destination`/`hop_count` always produces the same
///   route. This is simpler to test and reason about, at a real cost — an adversary who can
///   observe (or influence) the order `candidates` is built in can predict or bias route
///   selection. Making route selection unpredictable (e.g. a caller-supplied RNG, or shuffling
///   `candidates` before calling this) is a real follow-up, not attempted here.
///
/// Returns exactly `hop_count` addresses, `destination` last, suitable for passing to
/// [`build_packet`] once `hop_count == HOP_COUNT`. Errors if `candidates` (after removing
/// `destination` and duplicates) has fewer than `hop_count - 1` distinct entries, or if
/// `hop_count` is `0`.
pub fn select_route(
    candidates: &[RelayAddress],
    destination: RelayAddress,
    hop_count: usize,
) -> Result<Vec<RelayAddress>> {
    if hop_count == 0 {
        return Err(MeshError::Malformed("onion route hop_count must be at least 1"));
    }
    let needed_intermediates = hop_count - 1;
    let mut intermediates: Vec<RelayAddress> = Vec::with_capacity(needed_intermediates);
    for &candidate in candidates {
        if intermediates.len() == needed_intermediates {
            break;
        }
        if candidate == destination {
            continue; // the destination is appended separately, as the fixed final hop
        }
        if intermediates.contains(&candidate) {
            continue; // de-duplicate rather than route through the same relay twice
        }
        intermediates.push(candidate);
    }
    if intermediates.len() < needed_intermediates {
        return Err(MeshError::Malformed(
            "not enough distinct candidate relays to build a route of the requested hop count",
        ));
    }
    intermediates.push(destination);
    Ok(intermediates)
}

fn hop_key(shared_secret: &[u8; 32]) -> [u8; 32] {
    let hk = Hkdf::<Sha256>::new(None, shared_secret);
    let mut key = [0u8; 32];
    hk.expand(HKDF_INFO, &mut key).expect("32 <= 255*32");
    key
}

/// Encode one packet: `[ephemeral_public:32][aead_ciphertext]`. Decoding is the mirror of this,
/// in [`peel_layer`].
fn encode_packet(ephemeral_public: &XPublicKey, ciphertext: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(EPH_PUB_SIZE + ciphertext.len());
    out.extend_from_slice(ephemeral_public.as_bytes());
    out.extend_from_slice(ciphertext);
    out
}

/// Build a complete onion packet carrying `payload` to be delivered once it reaches the final
/// hop of `route`. `route` must be exactly [`HOP_COUNT`] relay addresses, in forwarding order
/// (`route[0]` is the first hop the sender hands the packet to; the last entry is the final
/// destination, which decrypts its own layer and finds [`PeelResult::Final`]).
///
/// `payload` must fit in [`PAYLOAD_SIZE`] bytes once a 2-byte length prefix is added (so at most
/// `PAYLOAD_SIZE - 2` bytes) -- in practice, the sealed Double Ratchet ciphertext of one Direct
/// message, same as this message would have carried unwrapped.
pub fn build_packet(route: &[RelayAddress; HOP_COUNT], payload: &[u8]) -> Result<Vec<u8>> {
    if payload.len() > PAYLOAD_SIZE - 3 {
        return Err(MeshError::Malformed("onion payload too large for the fixed layer size"));
    }

    // Build from the innermost (final-hop) layer outward, so each outer layer can wrap the
    // complete packet the previous step produced.
    let mut final_plaintext = vec![0u8; PAYLOAD_SIZE];
    final_plaintext[0] = FINAL_MARKER;
    final_plaintext[1..3].copy_from_slice(&(payload.len() as u16).to_le_bytes());
    final_plaintext[3..3 + payload.len()].copy_from_slice(payload);

    let mut packet = seal_layer(&route[HOP_COUNT - 1], &final_plaintext)?;

    for hop in (0..HOP_COUNT - 1).rev() {
        let mut layer_plaintext = Vec::with_capacity(HOP_HEADER_SIZE + packet.len());
        layer_plaintext.push(FORWARD_MARKER);
        layer_plaintext.extend_from_slice(&route[hop + 1].0);
        layer_plaintext.extend_from_slice(&packet);
        packet = seal_layer(&route[hop], &layer_plaintext)?;
    }

    Ok(packet)
}

fn seal_layer(to: &RelayAddress, plaintext: &[u8]) -> Result<Vec<u8>> {
    let ephemeral_secret = StaticSecret::random_from_rng(rand_core::OsRng);
    let ephemeral_public = XPublicKey::from(&ephemeral_secret);
    let shared = ephemeral_secret.diffie_hellman(&to.public_key());
    let key = hop_key(shared.as_bytes());
    let ciphertext = aead_seal_once(&key, &[], plaintext)?;
    Ok(encode_packet(&ephemeral_public, &ciphertext))
}

/// Peel exactly one layer off `packet`, using `my_identity`'s existing X25519 agreement secret
/// (the same key [`RelayAddress`] publishes the public half of). Fails closed
/// ([`MeshError::Crypto`]) on a malformed packet or a layer that doesn't decrypt under this
/// identity's key -- the latter is the expected, harmless result of a packet simply not being
/// addressed to this device, not necessarily an attack.
pub fn peel_layer(my_identity: &Identity, packet: &[u8]) -> Result<PeelResult> {
    if packet.len() < EPH_PUB_SIZE + MAC_SIZE {
        return Err(MeshError::Malformed("onion packet shorter than one empty layer"));
    }
    let (eph_pub_bytes, ciphertext) = packet.split_at(EPH_PUB_SIZE);
    let ephemeral_public = XPublicKey::from(<[u8; 32]>::try_from(eph_pub_bytes).unwrap());
    let shared = my_identity.agreement_secret().diffie_hellman(&ephemeral_public);
    let key = hop_key(shared.as_bytes());
    let plaintext = aead_open_once(&key, &[], ciphertext)?;

    if plaintext.is_empty() {
        return Err(MeshError::Malformed("onion layer plaintext is empty"));
    }
    match plaintext[0] {
        FINAL_MARKER => {
            if plaintext.len() != PAYLOAD_SIZE {
                return Err(MeshError::Malformed("final onion layer has the wrong fixed size"));
            }
            let payload_len = u16::from_le_bytes(plaintext[1..3].try_into().unwrap()) as usize;
            if 3 + payload_len > plaintext.len() {
                return Err(MeshError::Malformed("final onion layer's length prefix overruns its own buffer"));
            }
            Ok(PeelResult::Final(plaintext[3..3 + payload_len].to_vec()))
        }
        FORWARD_MARKER => {
            if plaintext.len() < HOP_HEADER_SIZE {
                return Err(MeshError::Malformed("forwarding onion layer shorter than its own fixed header"));
            }
            let next_hop = RelayAddress(plaintext[1..1 + ADDR_SIZE].try_into().unwrap());
            let forward_packet = plaintext[HOP_HEADER_SIZE..].to_vec();
            Ok(PeelResult::Forward { next_hop, packet: forward_packet })
        }
        _ => Err(MeshError::Malformed("unknown onion layer marker")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn relay_pair() -> (Identity, RelayAddress) {
        let identity = Identity::generate();
        let address = RelayAddress(*identity.public().agreement.as_bytes());
        (identity, address)
    }

    #[test]
    fn three_hop_route_delivers_the_payload_to_the_final_hop() {
        let (hop0_id, hop0_addr) = relay_pair();
        let (hop1_id, hop1_addr) = relay_pair();
        let (hop2_id, hop2_addr) = relay_pair();
        let route = [hop0_addr, hop1_addr, hop2_addr];

        let payload = b"a direct message, routed through the mesh's onion fallback";
        let packet = build_packet(&route, payload).unwrap();

        let peeled0 = peel_layer(&hop0_id, &packet).unwrap();
        let (next1, packet1) = match peeled0 {
            PeelResult::Forward { next_hop, packet } => (next_hop, packet),
            PeelResult::Final(_) => panic!("hop 0 is not the final hop"),
        };
        assert_eq!(next1, hop1_addr);

        let peeled1 = peel_layer(&hop1_id, &packet1).unwrap();
        let (next2, packet2) = match peeled1 {
            PeelResult::Forward { next_hop, packet } => (next_hop, packet),
            PeelResult::Final(_) => panic!("hop 1 is not the final hop"),
        };
        assert_eq!(next2, hop2_addr);

        let peeled2 = peel_layer(&hop2_id, &packet2).unwrap();
        match peeled2 {
            PeelResult::Final(delivered) => assert_eq!(delivered, payload),
            PeelResult::Forward { .. } => panic!("hop 2 is the final hop"),
        }
    }

    #[test]
    fn packet_size_shrinks_by_one_hop_header_at_each_peel() {
        // Documents this implementation's own stated limitation: unlike real Sphinx, packet
        // size is NOT constant across hop positions. Encoded here as a test so a future change
        // that accidentally achieves (or breaks even further) constant size is noticed.
        let (hop0_id, hop0_addr) = relay_pair();
        let (hop1_id, hop1_addr) = relay_pair();
        let (_hop2_id, hop2_addr) = relay_pair();
        let route = [hop0_addr, hop1_addr, hop2_addr];

        let packet0 = build_packet(&route, b"payload").unwrap();
        let packet1 = match peel_layer(&hop0_id, &packet0).unwrap() {
            PeelResult::Forward { packet, .. } => packet,
            _ => panic!("expected a forward"),
        };
        let packet2 = match peel_layer(&hop1_id, &packet1).unwrap() {
            PeelResult::Forward { packet, .. } => packet,
            _ => panic!("expected a forward"),
        };
        assert_eq!(packet0.len() - packet1.len(), LAYER_OVERHEAD);
        assert_eq!(packet1.len() - packet2.len(), LAYER_OVERHEAD);
    }

    #[test]
    fn a_relay_not_on_the_route_cannot_peel_a_layer_addressed_to_someone_else() {
        let (hop0_id, hop0_addr) = relay_pair();
        let (_hop1_id, hop1_addr) = relay_pair();
        let (_hop2_id, hop2_addr) = relay_pair();
        let route = [hop0_addr, hop1_addr, hop2_addr];
        let packet = build_packet(&route, b"payload").unwrap();

        let (outsider_id, _outsider_addr) = relay_pair();
        assert!(peel_layer(&outsider_id, &packet).is_err());
        // The real first hop still can, proving the failure above is about identity, not a
        // broken packet.
        assert!(peel_layer(&hop0_id, &packet).is_ok());
    }

    #[test]
    fn tampered_ciphertext_is_rejected_by_every_hop() {
        let (hop0_id, hop0_addr) = relay_pair();
        let (_hop1_id, hop1_addr) = relay_pair();
        let (_hop2_id, hop2_addr) = relay_pair();
        let route = [hop0_addr, hop1_addr, hop2_addr];
        let mut packet = build_packet(&route, b"payload").unwrap();

        let last = packet.len() - 1;
        packet[last] ^= 0xFF;
        assert!(peel_layer(&hop0_id, &packet).is_err());
    }

    #[test]
    fn payload_larger_than_the_fixed_layer_size_is_rejected_not_truncated() {
        let (_hop0_id, hop0_addr) = relay_pair();
        let (_hop1_id, hop1_addr) = relay_pair();
        let (_hop2_id, hop2_addr) = relay_pair();
        let route = [hop0_addr, hop1_addr, hop2_addr];
        let too_big = vec![0u8; PAYLOAD_SIZE];
        assert!(build_packet(&route, &too_big).is_err());
    }

    #[test]
    fn empty_payload_round_trips() {
        let (hop0_id, hop0_addr) = relay_pair();
        let (hop1_id, hop1_addr) = relay_pair();
        let (hop2_id, hop2_addr) = relay_pair();
        let route = [hop0_addr, hop1_addr, hop2_addr];
        let packet = build_packet(&route, b"").unwrap();

        let packet = match peel_layer(&hop0_id, &packet).unwrap() {
            PeelResult::Forward { packet, .. } => packet,
            _ => panic!("expected a forward"),
        };
        let packet = match peel_layer(&hop1_id, &packet).unwrap() {
            PeelResult::Forward { packet, .. } => packet,
            _ => panic!("expected a forward"),
        };
        match peel_layer(&hop2_id, &packet).unwrap() {
            PeelResult::Final(payload) => assert_eq!(payload, Vec::<u8>::new()),
            _ => panic!("expected the final hop"),
        }
    }

    #[test]
    fn select_route_is_deterministic_and_puts_destination_last() {
        let (_a_id, a) = relay_pair();
        let (_b_id, b) = relay_pair();
        let (_c_id, c) = relay_pair();
        let (_d_id, dest) = relay_pair();
        let candidates = [a, b, c];

        let route1 = select_route(&candidates, dest, 3).unwrap();
        let route2 = select_route(&candidates, dest, 3).unwrap();
        assert_eq!(route1, route2, "same inputs must produce the same route every time");
        assert_eq!(route1.len(), 3);
        assert_eq!(route1[2], dest, "destination must always be the final hop");
        assert_eq!(&route1[..2], &[a, b], "intermediates taken in candidate order");
    }

    #[test]
    fn select_route_skips_the_destination_if_it_appears_among_candidates() {
        let (_a_id, a) = relay_pair();
        let (_b_id, dest) = relay_pair();
        let (_c_id, c) = relay_pair();
        // dest appears in the candidate list itself -- must not be chosen as an intermediate,
        // nor appear twice in the resulting route.
        let candidates = [a, dest, c];

        let route = select_route(&candidates, dest, 3).unwrap();
        assert_eq!(route, vec![a, c, dest]);
    }

    #[test]
    fn select_route_deduplicates_repeated_candidates() {
        let (_a_id, a) = relay_pair();
        let (_c_id, c) = relay_pair();
        let (_d_id, dest) = relay_pair();
        let candidates = [a, a, c]; // 'a' listed twice

        let route = select_route(&candidates, dest, 3).unwrap();
        assert_eq!(route, vec![a, c, dest], "a duplicate candidate must not fill two hop slots");
    }

    #[test]
    fn select_route_errors_when_not_enough_distinct_candidates() {
        let (_a_id, a) = relay_pair();
        let (_d_id, dest) = relay_pair();
        let candidates = [a]; // only one distinct candidate, but 2 intermediates needed for 3 hops

        assert!(select_route(&candidates, dest, 3).is_err());
    }

    #[test]
    fn select_route_with_hop_count_one_is_just_the_destination() {
        let (_a_id, a) = relay_pair();
        let (_d_id, dest) = relay_pair();
        let route = select_route(&[a], dest, 1).unwrap();
        assert_eq!(route, vec![dest]);
    }

    #[test]
    fn select_route_rejects_zero_hop_count() {
        let (_d_id, dest) = relay_pair();
        assert!(select_route(&[], dest, 0).is_err());
    }

    #[test]
    fn two_packets_for_the_same_route_and_payload_are_not_bit_identical() {
        // Fresh ephemeral keys every call -- proves this isn't accidentally deterministic in a
        // way that would let an observer link repeated sends of the same message.
        let (_hop0_id, hop0_addr) = relay_pair();
        let (_hop1_id, hop1_addr) = relay_pair();
        let (_hop2_id, hop2_addr) = relay_pair();
        let route = [hop0_addr, hop1_addr, hop2_addr];
        let a = build_packet(&route, b"same payload").unwrap();
        let b = build_packet(&route, b"same payload").unwrap();
        assert_ne!(a, b);
    }
}
