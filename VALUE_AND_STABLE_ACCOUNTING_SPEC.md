# ITS Value, AI Token Usage & Stable Accounting Specification

Status: Draft – Unreleased
Baseline: ITS v1.5.0 (Concept DOI: 10.5281/zenodo.24055640)
Date-Baseline: 2026-12-12

## 1. Purpose
This specification defines how value generated through AI training, fine-tuning,
and inference on `.seal`-protected works, ideas, and data shall be measured,
denominated, and distributed automatically to Original Creators, Contributors,
and data or idea providers without introducing a speculative coin.

Core separation:
- Compute and AI tokens shall mean the measurement unit of usage.
- SAU (Stable Accounting Unit) shall mean the settlement unit of account.
- Backing shall mean a segregated reserve basket.
- Measurement (NFO), normative impact evaluation (TGO), and payout (ITS)
  remain separate functions.

## 2. Stable Accounting Unit (SAU)
2.1 SAU is a unit of account, not a tradeable speculative coin.
2.2 SAU is backed by a defined reserve basket:
- Fiat escrow / SDR basket (primary stability layer),
- TEE-verified compute credits (minor slice, standardized baseline),
- optionally short-term sovereign/commodity reserve (subject to TGO vote).
2.3 Backing weights are configured by Threshold Consensus and published on-chain.
  [Initial weights: e.g. 80% Fiat/SDR, 15% Compute-Credit, 5% Reserve — to be completed]
2.4 SAU has no public order book, no AMM pool, no staking yield, and grants zero
governance weight.
2.5 Transfers are restricted to Registered Wallets, escrow/bond pools, treasury,
and payout contracts. Commercial fiat redemption is KYC-gated under TGO policy.
2.6 Proof of Reserves shall be published quarterly with independent verifier
attestation.

## 3. Value Measurement (AI Token Usage)
3.1 Every training, fine-tuning, distillation, or inference event touching a
registered `.seal` hash, registered idea, or registered data contribution shall
emit a Usage Event:
`(sealId, modelId, operatorId, tokenCount, usageEpoch, usageClass, evidenceHash)`
3.2 `tokenCount` includes input, output, fine-tuning, and distillation tokens.
3.3 `evidenceHash` commits to canary/watermark/ZK proof and NOTICE provenance;
raw payload shall never be included.
3.4 Measurement is performed via NFO Usage Oracle under ESCP containment and
attested by at least two independent Multi-Eye quorums.

## 4. Pre-Usage Quote and Escrow (No Surprise Costs)
4.1 Before decryption, training, or inference starts, the operator must request
a binding Pre-Usage Quote from `ITSQuoteEngine`:
`Quote = BaseProvenanceValue × ImpactMultiplier(TGO) × UsageClassFactor × EstimatedVolume`
4.2 The operator must fund Escrow/Bond equal to the Quote before access is
released. No Escrow/Bond shall mean no decryption or execution.
4.3 True-up:
- If actual token usage exceeds estimate, additional settlement is capped at a
  pre-configured ceiling (e.g. +20% of initial Quote, or a fixed multiple of
  Escrow) unless a new Quote is requested.
- Positive impact revision by TGO may trigger supplementary payout to creators
  from Impact Fund or reserve without open-ended liability for the operator.
4.4 Expired or unused Escrow is refunded minus oracle and attestation fees.

## 5. Automated Distribution
5.1 Once Usage Attestation reaches quorum, `ITSRoyaltyEngine` settles SAU:
- Original Creator (Aura-bound): creator_bps
- Contributors / data providers: contributors_bps (via merkle/impact distributor)
- Collective Treasury: treasury_bps
- Total must equal 10000 bps.
5.2 No manual approval is required after valid attestation and escrow release.
5.3 Non-payment, bypass of Escrow, or unauthorized usage triggers staged
network remedies under License 5.4 and TGO policy.

## 6. Dual-Chain Mapping
- Operative Chain: transient usage events, quote execution, payout settlement,
  zeroization after settlement.
- Storage Chain: WORM storage of attestation hashes, quote receipts, payout
  receipts, and Proof-of-Reserves roots. No raw payload, no plaintext balances.

## 7. Separation of Concerns
- NFO measures token usage and emits signed evidence.
- TGO evaluates absolute impact, feasibility/dependency, and normative weights.
- ITS executes quote, escrow, split, and payout in SAU.
- No single organ shall perform measurement, evaluation, and payout control.
