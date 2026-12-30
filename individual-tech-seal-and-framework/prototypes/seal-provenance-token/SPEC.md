# Seal Provenance Token – Specification v0.1

Status: Draft – Unreleased  
Baseline: ITS v1.6.0, NFO v1.3.0, TGO v1.6.0

## 1. Purpose

Define a standalone provenance and usage-marker system that can:

- run without the TGO network,
- work alongside existing hash pipelines,
- encrypt logs with post-quantum cryptography,
- export a Merkle root for later Storage-Chain anchoring,
- never create surveillance of end users,
- never punish without prior quorum process.

## 2. Token types

- **ProvenanceToken** – bound to a content hash at creation/export.
- **UsageMarker** – emitted per processing event, operator-level.
- **ViolationMarker** – issued only after Multi-Eye confirmation (Phase 4).
- **RemediationMarker** – issued on confirmed cooperation.

## 3. Non-surveillance invariants

1. Only hashes, never raw payloads.
2. Creator is represented by a commitment (never raw Aura).
3. Operator is represented by a commitment (never name/account).
4. Epoch-salted across domains to prevent correlation.
5. No end-user identifiers ever.
6. PQC-encrypted at rest.
7. Log rotation and zeroization supported.
8. No network egress required.

## 4. Token format

See `src/token.rs`. All fields are hashes, base64 signatures, or
enumerated classes. No free-form text fields in the base structure.

## 5. Log store

Append-only file of length-prefixed PQC-encrypted entries. Each entry
is encrypted with ML-KEM-768 key encapsulation + XChaCha20-Poly1305.

## 6. Merkle root

Computed over SHA3-256 hashes of all log entries in an epoch. Exportable
as a hex string. Can later be anchored via `StorageChain::anchor_merkle_root`.

## 7. Multi-Eye upgrade path

When connected to TGO:

- ViolationMarker issuance requires:
  - private notice (Phase 2),
  - response window (default 30 days),
  - Counter-Quorum opportunity (Phase 3),
  - Multi-Eye quorum (≥ 2 independent quorums).
- No ViolationMarker issued before Phase 4.
- Registry entries (if any) are hash-only.

## 8. Legal safeguards

- No retroactive sanctions.
- No criminal punishment.
- No public exposure without quorum confirmation.
- Mandatory law prevails.
- Fork and exit rights preserved.

## 9. Threat model

- Compromised operator: logs remain encrypted; operator can lie about
  its own past, but cannot retroactively forge another operator's
  signed markers without their key.
- Compromised server: attacker sees encrypted blobs, cannot read them
  without KEM secret key.
- Harvest-now-decrypt-later: PQC KEM protects against future quantum
  decryption.
- Operator-frame: because no raw content and no end-user identifiers
  are stored, an attacker who compromises a log cannot identify
  individuals.
