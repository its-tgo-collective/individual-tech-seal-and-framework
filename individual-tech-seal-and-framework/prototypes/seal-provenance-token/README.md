# seal-provenance-token

Standalone provenance and usage-marker system for `.seal`-protected data.

**Works today, without the TGO network.**
Designed to be upgraded later to Storage-Chain anchoring without changing
the token format.

## What it does

1. Attaches a signed **ProvenanceToken** to any content hash.
2. Records **UsageMarkers** for every processing event (training,
   inference, redistribution, derivative) at operator level.
3. Encrypts all logs with **post-quantum cryptography**
   (ML-KEM-768 / Kyber768 + XChaCha20-Poly1305).
4. Signs tokens with **ML-DSA-65 / Dilithium3**.
5. Exports a **Merkle root** that can later be anchored on the
   Storage Chain (WORM) when the network exists.
6. **Does not** store raw content, personal data, or end-user identifiers.
7. **Does not** call the network. Runs completely offline / on-prem.

## What it does NOT do

- No violation markers without prior quorum process (Phase 4 only).
- No public registry entry.
- No personal sanctions.
- No surveillance of end users.
- No model destruction.

## Non-surveillance guarantees

- Only **hashes** are logged, never raw payloads.
- Creator identity is a **commitment** (HKDF-derived), never the raw Aura.
- Operator is a **pseudonym commitment**, never a name/account.
- **Epoch-salting** prevents cross-domain correlation.
- **No end-user identifiers** anywhere.
- PQC encryption means logs cannot be retroactively decrypted by
  harvest-now-decrypt-later attackers.

## How it integrates with existing hash pipelines

In an existing pipeline that already computes a content hash `H`:

    H = SHA3-256(content)                  # unchanged
    token = ProvenanceToken::new(H, ...)   # detached, signed
    provenance_hash = H(domain || H || token_fields)
    enriched_hash  = H("enriched-hash-v1" || H || provenance_hash)

Pipelines that support metadata store `token` alongside `H`.
Pipelines that only store one hash use `enriched_hash` (optional)
and log `token` to the encrypted log store.

Original content addressing is preserved; provenance is additive.

## Build

    cargo build --release
    cargo run --release

## Legal boundary

- No retroactive criminal punishment.
- No automatic sanctions.
- Registry entries (if later connected to TGO) require:
  private notice → response window → Counter-Quorum → Multi-Eye quorum.
- Mandatory law always prevails.

## Upgrade path to TGO

The exported Merkle root is a 32-byte hash. When the TGO network is live:

    StorageChain::anchor_merkle_root(merkle_root, epoch)

Nothing in the token format or log format changes.
This is the "build now, integrate later" bridge.
