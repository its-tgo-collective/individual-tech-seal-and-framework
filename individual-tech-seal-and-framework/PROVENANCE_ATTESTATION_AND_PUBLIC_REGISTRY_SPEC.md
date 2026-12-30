# Provenance Attestation & Public Registry Specification

Status: Draft – Unreleased  
Baseline: ITS v1.6.0 (Concept DOI: 10.5281/zenodo.24055640; Version DOI: 10.5281/zenodo.25455217)  
TGO Baseline: v1.6.0 (Concept DOI: 10.5281/zenodo.24056813)  
NFO Baseline: v1.3.0 (Concept DOI: 10.5281/zenodo.24698749)  
Date-Baseline: 2026-12-20  
License: Specifications and code: ITS Public License v1.2.0; concept text: CC0-1.0.

## 1. Purpose

This specification defines how provenance marks, usage logs, and
attestations are used to make unauthorized or non-compliant data
processing verifiable — without turning the network into a surveillance
system and without public exposure before facts are confirmed.

Core rule:
- No public registry entry without prior private process.
- No raw payloads, no personal data, no premature accusation.
- Public visibility only after Multi-Eye confirmation, notice, and an
  opportunity to respond.

This is not a punishment system. It is a provenance and accountability
layer that lets the network distinguish between compliant processing,
open questions, and confirmed non-cooperation or manipulation.

## 2. Core Principle: Reverse the Asymmetry Without Creating a New One

Tokenization, usage logs, and provenance seals already exist in modern
AI and cloud pipelines. This specification does not create new
surveillance; it requires that existing logs be:
- signed,
- anchored on the Storage Chain (WORM),
- attested by independent Multi-Eye quorums,
- and made available to the governed actor for response before any
  public step.

The direction is reversed:
- previously, the powerful actor logs the citizen;
- here, the processing itself becomes auditable by independent quorums.

Public visibility is the last step, not the first.

## 3. Five-Phase Process

### Phase 0 — Sealing and Provenance
- Every input, work, or dataset carries a provenance record:
  - content hash,
  - creator/Aura binding (where applicable),
  - timestamp,
  - machine-readable reservation (e.g. TDM opt-out, anti-AI policy),
  - license reference.
- The record is anchored via `.seal` manifest or equivalent Provenance
  Seal.
- No public exposure at this phase.

### Phase 1 — Confidential Finding
- A Usage Event, Canary hit, fingerprint match, or other signal is
  recorded.
- The finding remains confidential.
- NFO emits a signed Finding Report to the Storage Chain (hash-only).
- No registry entry, no public statement, no sanction.

### Phase 2 — Private Notice and Conversation
- TGO or an authorized coordinator contacts the affected operator
  privately.
- The operator receives:
  - the attested facts (hashes/proofs, not raw data),
  - the policy or reservation invoked,
  - a defined response window (default: 30 days).
- This is a request for dialogue, not an accusation.
- No public registry entry is allowed before this phase is completed.

### Phase 3 — Response, Counter-Quorum, and Review
- The operator may submit a Counter-Proof or explanation.
- A second independent Multi-Eye quorum reviews the response.
- Safeguards:
  - rebuttable evidence,
  - minority veto suspends escalation,
  - no single actor decides,
  - no secret committees.
- If the response resolves the issue (good faith, correction, license,
  remediation), no registry entry is made.

### Phase 4 — Confirmed Registry Entry
A public registry entry is created only if at least one of the following
is confirmed by Multi-Eye quorum:
- continued non-cooperation after valid notice,
- deliberate manipulation or falsification of provenance/attestation,
- repeated unauthorized processing after prior resolution,
- categorical violation defined in the ITS Public License.

Registry entries are:
- hash-based / proof-based, not raw data,
- accompanied by a short factual summary,
- limited to what is necessary for accountability,
- reversible or correctable via Counter-Quorum,
- clearly separated into:
  - Provenance Registry,
  - Free-Rider Registry,
  - Authorized Sensing Registry.

### Phase 5 — Staged Network Consequences
After a confirmed registry entry, remedies remain proportionate:
- warning / correction notice,
- mandatory review or audit,
- escrow/bond consequences where a Smart Contract already authorized
  them,
- limitation or withdrawal of network cooperation,
- exclusion from bounty/SAU/certification structures.

No public shaming before Phase 4. No criminal accusation. No model
destruction. No retrospective criminal punishment.

## 4. What This Specification Explicitly Forbids

- Public naming or exposure before private notice and quorum review.
- Publication of raw payloads, personal data, or unverified claims.
- Use of the registry as a tool for personal revenge, competition
  advantage, or political pressure.
- Automatic sanctions triggered by a single automated signal without
  quorum attestation.
- Retroactive criminal liability.
- Permanent blacklisting without review.

## 5. Data Model

Minimum fields for a Finding / Attestation Event:

- event_id
- seal_id / dataset_id
- provenance_hash
- usage_class (training, inference, redistribution, derivative, etc.)
- operator_id (pseudonymous or registered)
- token_count / usage_epoch
- evidence_hash (canary, fingerprint, attestation)
- timestamp
- policy_reference
- quorum_signatures
- phase_status (finding, notice, response, confirmed, resolved)

Storage:
- Operative Chain: transient session data, zeroized after use.
- Storage Chain (WORM): event hashes, quorum signatures, registry
  anchors, response receipts.
- No raw payloads, no plaintext identifiers.

## 6. Multi-Eye and Quorum Rules

- At least two independent attestation quorums for any confirmed
  finding.
- Guaranteed Counter-Quorum right for the affected party.
- Minority veto (>= 20% of hardware-bound members) suspends escalation
  for review.
- Sortition / rotation of evaluators where practicable.
- Public conflict-of-interest register and mandatory recusal.
- No single admin, founder, or state may create or remove a registry
  entry alone.

## 7. Relationship to Repositories

- **ITS:** `.seal` manifest carries provenance seal and policy
  references; Smart Contracts enforce only already-authorized
  consequences.
- **TGO:** Coordinates notice, dialogue, quorum review, and registry
  governance; maintains the public registry structure.
- **NFO:** Measures and attests findings; supplies evidence hashes and
  ZK proofs; no raw payloads.
- **DNS-Mesh:** Physical-layer anomalies can serve as supplementary
  evidence, subject to Multi-Eye quorum.
- **Art:** Creative works use the same provenance seal and registry
  logic for commercial or derivative usage.

## 8. Legal and Ethical Guardrails

- No public exposure without verified facts and prior notice.
- Registry entries must respect privacy, proportionality, and
  correction rights.
- Mandatory law prevails; this registry does not replace courts,
  regulators, or statutory remedies.
- The goal is accountability and reversible pressure, not humiliation
  or punishment.

## 9. Summary

This specification defines a reverse-provenance mechanism:
- seal inputs and logs,
- keep findings private,
- seek dialogue,
- verify through independent quorums,
- only then, if confirmed, make a minimal public registry entry and
  apply proportionate network consequences.

No punishment before process. No exposure before facts. No surveillance
of citizens — only auditable traces of processing power.

## 10. Enforcement Tokens, Violation Markers & Independent Processing Watermarks

### 10.1 Purpose
This section defines non-personal, operator-level markers that are attached
independently to processing events, datasets, or infrastructure whenever
policy compliance, provenance, or cooperation cannot be verified.

They are not criminal penalties and not personal sanctions.
They are cryptographically verifiable signals on the processing level,
used by TGO/Multi-Eye to preserve the audit chain and to apply
proportionate network consequences only where already authorized.

### 10.2 Marker Types

1. **Provenance Marker (neutral)**
   - Attached to every `.seal`-bound dataset/work at creation/export.
   - Contains: content hash, provenance hash, policy hash, epoch.
   - No violation implied. No public registry entry.

2. **Usage Marker (neutral/operational)**
   - Emitted per attested processing event at operator level.
   - Contains: provenance hash, usage_class, operator_commitment,
     token_count/epoch, evidence_hash.
   - Pseudonymous. No end-user identifier.

3. **Violation Marker (enforcement token)**
   - Issued only after Phase 4 confirmation under Section 3.
   - Conditions: private notice completed, response window elapsed,
     Counter-Quorum opportunity given, Multi-Eye quorum confirms
     non-cooperation, manipulation, or repeated violation.
   - Contains: violation class, policy reference, quorum signatures,
     time-lock, appeal/Counter-Quorum status.
   - Operator-level, not individual-level.

4. **Remediation Marker**
   - Issued when the operator cooperates, corrects, or completes
     required remediation.
   - Suspends or removes network consequences, while preserving the
     historical audit chain (WORM).

### 10.3 Independent Watermarks / Log Seals

Watermarks are independent markers embedded at the data/processing layer
and separated from any citizen identity:

- **Content Watermark:** robust, per-export token bound to the operator
  or export context (not to an end user).
- **Log Seal:** every attestation/log entry is signed by the emitting
  system, hashed, and anchored via NFO/Multi-Eye quorum on the Storage
  Chain (WORM).
- **Processing Watermark:** identifiers inside model/data pipeline
  metadata or output traces that prove processing from a protected
  provenance source without revealing raw content.
- **Canary Marker:** probabilistic evidence of ingestion; used only as
  supporting evidence, not as sole proof.

Rules:
- No watermark or log seal may contain raw personal data, end-user IDs,
  device IDs, or plaintext content.
- All markers are domain/epoch-salted and non-linkable across domains
  without quorum authorization.
- Markers are rebuttable: Counter-Quorum may invalidate or correct them.
- Markers are not transferable and cannot be bought, sold, or waived.

### 10.4 Issuance and Governance

- No Violation Marker may be issued unilaterally.
- Required: Multi-Eye quorum (>= two independent attestation quorums),
  documented findings, prior notice, response window, and
  Counter-Quorum verification.
- Minority veto suspends issuance for review.
- No secret committees; all marker issuances, signatures, and
  rationales are on-chain and verifiable.
- A fork or exit right remains available for any participant rejecting
  the governance decision.

### 10.5 Consequences (Staged and Reversible)

Consequences are network-level and only where already authorized:
- warning / correction notice,
- mandatory audit or review,
- escrow/bond consequences via pre-authorized Smart Contract terms,
- limitation or withdrawal of network cooperation,
- exclusion from bounty/SAU/certification structures.

No criminal punishment. No retroactive liability. No public exposure
before Phase 4. No model destruction as automatic consequence.

### 10.6 Smart Contract Interface (reference)

- `registerViolationMarker(markerId, violationClass, quorumSignatures, timeLock)`
- `registerRemediationMarker(markerId, evidenceHash)`
- `revokeMarker(markerId, counterQuorumSignature)`
- `applyStagedConsequence(markerId, stage)`
- `recordAppeal(markerId, counterQuorumSignature)`

Marker IDs are hashes; events are WORM-anchored. Contract actions apply
only to already authorized wallets, bonds, escrows, or network services.

### 10.7 Non-Surveillance Guarantee

- Markers describe processing and operators, not citizens.
- No end-user profiling, no location tracking, no identity correlation.
- Aggregation and k-anonymity apply to all public/market reports.
- Re-identification requires a separate legal basis and Multi-Eye
  authorization.
- The chain remains auditable without creating a surveillance system
  over individuals.

## 11. Standalone Reference Implementation (pre-TGO)

A working reference exists at `prototypes/seal-provenance-token/`.
It implements:
- ProvenanceToken and UsageMarker with ML-DSA-65 signatures,
- encrypted log store with ML-KEM-768 + XChaCha20-Poly1305,
- Merkle-root export compatible with future
  `StorageChain::anchor_merkle_root(root, epoch)`.

Invariants:
- No network egress.
- No end-user identifiers, no raw content.
- ViolationMarker issuance remains gated by Multi-Eye Phases 1–4 and is
  not triggered by this prototype.
