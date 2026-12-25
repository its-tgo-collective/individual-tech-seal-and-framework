# ITS .seal Reference Prototype (v0.3 Draft)

Status: Draft – Unreleased  
Baseline: ITS v1.6.0 (Concept DOI: 10.5281/zenodo.24055640; Version DOI: 10.5281/zenodo.25455217)  
License: ITS Public License v1.2.0 for code/specs; concept texts CC0-1.0.

## Purpose
Prototype implementation of the `.seal` container format with:
- Aura-bound key derivation (prototype: HKDF-SHA3-256; production: Z6/PUF/TEE)
- Dual-layer payload (Result + Context/Swamp)
- Ed25519 manifest signing
- Policy enforcement (anti-AI, commercial gate, derivatives)
- Trap declaration inside the seal (declarative only, no active logic)
- External Swamp Responder (NFO/TGO node) with quorum-gated poison classes
- Legal Boundary: traps only return decoys/canaries and never attack external systems

## Poison Classes
- `Detection`: canary only, always allowed
- `Taint`: returns creator-registered decoy payload + canary (primary legal headache)
- `TriggerBackdoor`: research placeholder + Multi-Eye 2-of-2
- `EmbeddingPoison`: research placeholder + Multi-Eye 2-of-2
- `PreferencePoison`: research placeholder + Multi-Eye 3-of-5

## Research Swap Points
Search for `SWAP POINT` in `src/swamp_responder.rs` and `src/trap.rs`.
- Z6/PUF/TEE binding (currently HKDF in `src/aura.rs`)
- PQC hybrid signatures (ML-KEM/ML-DSA; currently Ed25519)
- Real ML poisoning pipelines for the three research classes
- Storage Chain / dynamic ratcheting / threshold recovery (follow-up specs)

## Build
    cargo build --release
    cargo run --release
