<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/mesh-banner-dark.png">
  <img src="docs/assets/mesh-banner-light.png" width="100%" alt="Project Mesh: the open protocol and Rust core behind Betar. The stack, from top: Betar app, UniFFI bindings, encryption, mesh routing, transports, and the Nostr relay bridge.">
</picture>

# Project Mesh

**The open protocol and Rust core behind Betar.**

*Delay-tolerant, end-to-end encrypted communication over Bluetooth LE and Wi-Fi Direct,*
*bridged to the open Nostr relay network when any device reaches the internet.*

[![Core tests](https://img.shields.io/badge/core%20tests-220%20passing-0A7A5A)](core/)
[![Rust](https://img.shields.io/badge/Rust-1.96-0A7A5A?logo=rust&logoColor=white)](rust-toolchain.toml)
[![App](https://img.shields.io/badge/app-Betar%20for%20Android-0A7A5A?logo=android&logoColor=white)](https://github.com/konkomaji/betar)
[![Code licence](https://img.shields.io/badge/code%20licence-AGPL--3.0--or--later-lightgrey)](LICENSE)
[![Docs licence](https://img.shields.io/badge/docs%20licence-CC%20BY--SA%204.0-lightgrey)](docs/GOVERNANCE.md)
[![Status](https://img.shields.io/badge/status-pre--alpha-orange)](docs/IMPLEMENTATION-STATUS.md)

**[Read the whitepaper](WHITEPAPER.md)** &middot; **[Betar app repo](https://github.com/konkomaji/betar)** &middot; **[Betar website](https://konkomaji.com/betar/)**

**Developed by [Konko Maji](https://konkomaji.com/)**

</div>

---

## What this repo is

Project Mesh is a communication protocol with no server. This repository holds three things:

- the protocol specification and design docs,
- the shared Rust core (`core/`, the `mesh-core` crate) that implements it,
- the research, threat model and live status behind both.

**This repo does not hold the app.** The Android app is **Betar**, in its own repository:
**[konkomaji/betar](https://github.com/konkomaji/betar)**. Betar includes this repo as a git
submodule at `core/`. Every app built on this protocol uses the same implementation of the
cryptography and the mesh engine. For the app's features, screenshots, releases and build
steps, go to the [Betar repo](https://github.com/konkomaji/betar).

## Why it exists

A server is a single point of control. Someone can subpoena it, order it offline or buy it.
Whoever controls the server decides who can speak.

In 2026, Iran had an 88-day national internet shutdown, the longest on record. France's
government asked its mobile carriers to be ready to block four social platforms for several
hours. India ordered GitHub to restrict three repositories of Bitchat, a Bluetooth-mesh
messenger with no server. Each action targeted a whole platform, because no smaller lever
existed.

Project Mesh removes that lever. No node is a hub. Any node can relay for any other node. If one
device, one relay or one country's internet goes down, the rest of the network continues.

Bitchat is the direct inspiration: Bluetooth mesh for local reach, public relays for longer
reach, and no account or phone number. Project Mesh has its own independent cryptographic core.
Betar adds a feed, Community Notes and group chat on top, not only direct messages.

## How it works

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/travel-dark.png">
  <img src="docs/assets/travel-light.png" width="100%" alt="How a post travels: 1, the sender's phone signs it. 2, it hops phone to phone over Bluetooth and Wi-Fi Direct. 3, when any phone is online, it reaches open Nostr relays. 4, people far away read it.">
</picture>

```mermaid
flowchart TB
  app["Betar app (Kotlin, Jetpack Compose)"] --> ffi["UniFFI bindings"]
  ffi --> core
  subgraph core["mesh-core (Rust)"]
    direction TB
    crypto["Encryption: Noise XX, Double Ratchet, PQXDH, MLS, onion fallback"]
    route["Mesh routing: multi-hop store and forward, padded envelopes"]
    crypto --> route
  end
  route --> ble["Bluetooth LE"]
  route --> wfd["Wi-Fi Direct"]
  app -. "when any phone is online" .-> nostr["Nostr relays"]
```

The app calls one Rust core through UniFFI. The core encrypts, pads and routes every envelope.
Phones pass envelopes to each other over Bluetooth LE and Wi-Fi Direct. The Nostr relay bridge
lives in the app today, not in the core.

## At a glance

| | |
|---|---|
| **Crypto** | Noise `XX` into a Double Ratchet. X3DH plus hybrid post-quantum PQXDH (ML-KEM-1024) for offline first contact. MLS groups (RFC 9420) with member removal and self-update. Argon2id passphrase channels. Envelope-size padding against traffic analysis. Sphinx-style onion routing as a fallback path only. |
| **Transport** | BLE (dual-role GATT) and Wi-Fi Direct, behind one mesh engine. Store-carry-forward gossip over multiple hops, with TTL, rate limiting and an optional client puzzle. A Nostr relay bridge connects a local mesh cluster to the internet when one device in it goes online. LoRa (865 to 868 MHz, India's licence-free band) is Phase 3 planning. |
| **Confidence** | 220 Rust tests pass (`cargo test --workspace`, re-run 2026-12-04). A DTN simulation harness that found a real relay bug. A wire-parser fuzzing harness that has not run yet. |
| **What it is not** | No server, no account, no cloud. No independent security audit yet. See [`docs/THREAT-MODEL.md`](docs/THREAT-MODEL.md). |

## Status

**Pre-alpha.** [`docs/IMPLEMENTATION-STATUS.md`](docs/IMPLEMENTATION-STATUS.md) has the status of
each component. This is the short version.

**Built and unit-tested in `core/`:** identity (Ed25519 and X25519), the Noise `XX` handshake
into a Double Ratchet, X3DH and hybrid PQXDH for first contact when both people are never online
at once, MLS groups (via `openmls`) with add, remove and self-update, Argon2id channels, the
envelope wire format and Bloom-filter gossip summaries, the store-carry-forward mesh engine,
envelope-size padding, Sphinx-style onion packets with route selection and hop forwarding,
encryption at rest (`redb` plus AEAD), and a UniFFI surface for all of it. A
[DTN simulation harness](core/src/dtn_sim.rs) drives the real relay engine through scripted
contact schedules, with no hardware.

**Not done in the protocol:**

- There has been no independent security audit. This is a hard gate before any general release.
  See [`docs/GOVERNANCE.md`](docs/GOVERNANCE.md) section 3.
- The [fuzzing harness](core/fuzz/) has not run. It does not build on the Windows development
  machine (an MSVC and `cdylib` linker conflict). It needs Linux or CI.
- The Nostr relay bridge works in the Betar app (Kotlin). It is not in `core/` yet.
- Onion routing has no peer discovery for routes. It is a fallback path, not the default.
- LoRa is design only. No hardware has been bought. See [`docs/HARDWARE-LORA.md`](docs/HARDWARE-LORA.md).
- iOS comes later. It is paused, not dropped.

**The app.** Betar's status is in [its own repo](https://github.com/konkomaji/betar). In short:
the app was redesigned on 2026-12-03 and 2026-12-04. It builds and passes lint. The redesign has
not been tested on a phone yet.

## Documentation map

| Document | What it covers |
|---|---|
| [`WHITEPAPER.md`](WHITEPAPER.md) | The research paper: problem, design, protocol, evaluation |
| [`docs/IMPLEMENTATION-STATUS.md`](docs/IMPLEMENTATION-STATUS.md) | Live status: what is built and what is design only, per component |
| [`docs/PROGRESS.md`](docs/PROGRESS.md) | Dated log, one entry per work session |
| [`docs/RESEARCH-FINDINGS.md`](docs/RESEARCH-FINDINGS.md) | Verified research and corrections |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | System layers, the Rust core, module boundaries, the mesh-to-relay bridge |
| [`docs/TRANSPORT.md`](docs/TRANSPORT.md) | BLE mesh, Wi-Fi Direct, LoRa, and what iOS and Android radios allow |
| [`docs/ROUTING-PROTOCOL.md`](docs/ROUTING-PROTOCOL.md) | Store-carry-forward routing, packet format, dedup, TTL |
| [`docs/CRYPTOGRAPHY.md`](docs/CRYPTOGRAPHY.md) | Identity, Noise, Double Ratchet, MLS, PQXDH, onion routing |
| [`docs/THREAT-MODEL.md`](docs/THREAT-MODEL.md) | Adversaries, assets, attacks, mitigations, non-goals |
| [`docs/HARDWARE-LORA.md`](docs/HARDWARE-LORA.md) | LoRa gateway plan, the 865 to 868 MHz band, node design |
| [`docs/DISTRIBUTION.md`](docs/DISTRIBUTION.md) | F-Droid and direct APK, no Google services, reproducibility |
| [`docs/REPRODUCIBLE-BUILD.md`](docs/REPRODUCIBLE-BUILD.md) | Pinned toolchain, build steps, what is verified reproducible |
| [`docs/GOVERNANCE.md`](docs/GOVERNANCE.md) | Licence, stewardship, contribution model |
| [`docs/COMPLIANCE.md`](docs/COMPLIANCE.md) | Spectrum compliance, licence, no-warranty position |
| [`docs/ROADMAP.md`](docs/ROADMAP.md) | Phases and milestones |
| [`docs/REFERENCES.md`](docs/REFERENCES.md) | Citations, prior art, standards |
| [`docs/BETAR-TRANSITION.md`](docs/BETAR-TRANSITION.md) | The rename and repo-split tracker (Part 0 is the current state) |

Three docs describe the app, not the protocol. They stay here for now:
[`docs/DESIGN-BRIEF.md`](docs/DESIGN-BRIEF.md) (section 0 is the current design, dated
2026-12-04), [`docs/FEATURES.md`](docs/FEATURES.md), and
[`docs/LOCALIZATION-UX.md`](docs/LOCALIZATION-UX.md) (retired on 2026-12-04).

## Repository layout

```
project-mesh/
├── README.md, WHITEPAPER.md    : overview and research paper
├── LICENSE                     : AGPL-3.0-or-later
├── rust-toolchain.toml         : pinned Rust version
├── .cargo/config.toml          : linker flags (16 KB page alignment for Android)
├── docs/                       : specifications, live status, progress log
└── core/                       : mesh-core, the shared Rust core
    ├── fuzz/                   : cargo-fuzz targets for every wire-format parser
    └── src/
        ├── identity.rs           : Ed25519 + X25519 identity, fingerprint
        ├── crypto/               : Noise XX, Double Ratchet, X3DH, PQXDH, channels,
        │                           padding, onion packets
        ├── groups.rs             : MLS groups (RFC 9420, via openmls)
        ├── envelope.rs           : wire format, content-derived envelope IDs
        ├── bloom.rs              : Bloom filter (gossip summary vectors)
        ├── engine.rs             : in-memory store, dedup, TTL, priority eviction
        ├── persistence.rs        : encrypted-at-rest envelope store (redb + AEAD)
        ├── durable.rs            : engine + persistence together (restart-safe)
        ├── puzzle.rs             : client puzzle (optional proof-of-work)
        ├── relay.rs              : mesh engine loop, gossip, relay, rate limiting
        ├── onion_relay.rs        : onion routing, intermediate-hop forwarding
        ├── dtn_sim.rs            : DTN simulation harness
        ├── transport.rs          : radio abstraction trait
        └── ffi*.rs               : UniFFI surface: identity, crypto, MLS, transport,
                                    prekeys, onion, mesh node
```

## Building and testing the core

1. `cargo test --workspace` runs the Rust test suite for `mesh-core`.
2. `cargo run --release --bin uniffi-bindgen -- generate --library target/release/mesh_core.dll --language kotlin --out-dir core/generated`
   regenerates the Kotlin bindings. Use the `.so` or `.dylib` name on Linux or macOS.

`core/` is a plain Rust crate. You do not need the Android SDK or NDK to build or test it.
`rust-toolchain.toml` pins the Rust version. [`docs/REPRODUCIBLE-BUILD.md`](docs/REPRODUCIBLE-BUILD.md)
lists the full toolchain. Reproducibility is verified on one machine only, not across machines.

To build the Android app, see the [Betar README](https://github.com/konkomaji/betar#building).

## Distribution

Betar ships first through F-Droid and direct APK download, not through an app store. An app
store is also a single point of control. Apple and Google both removed Bitchat from their
stores in some countries at a government's request. A direct APK cannot be pulled back the same
way. See [`docs/DISTRIBUTION.md`](docs/DISTRIBUTION.md).

## Licence

Code: **[AGPL-3.0-or-later](LICENSE)**. Copyleft keeps forks open. See
[`docs/GOVERNANCE.md`](docs/GOVERNANCE.md) for the reasons. Documentation: **CC BY-SA 4.0**.

## Scope and honesty

These docs say what is hard or not possible. Examples: iOS limits background Bluetooth. Long
distances need radio hardware. A user who never reaches a relay stays local and sees thumbnail
images only. Some security properties are not provided at all. If a claim is a goal and not yet
proven, the docs say so.

Contributions to the protocol, the cryptography and the research are welcome. See
[`docs/GOVERNANCE.md`](docs/GOVERNANCE.md).

**Developed by [Konko Maji](https://konkomaji.com/)**
