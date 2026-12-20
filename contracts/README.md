# ITS Smart Contracts (On-Chain Enforcement)

This folder contains the Solidity smart contracts for the `.seal` ecosystem.

## Contracts Overview

- `ITSAuraRegistry.sol` — Aura / creator binding registry.
- `ITSBountyEngine.sol` — Zero-Day / vulnerability bounty pool and payouts.
- `ITSPenaltyRegistry.sol` — Violation attestations and slashing/penalty execution.
- `ITSQuoteEngine.sol` — Pre-Usage Quote and Escrow/Bond enforcement before decryption or AI usage.
- `ITSRoyaltyEngine.sol` — Automated SAU royalty split and usage settlement.
- `ITSSauLedger.sol` — Stable Accounting Unit (SAU) ledger backed by reserve basket; no AMM, no governance weight.
- `ITSTGOGovernance.sol` — Multi-Sig / governance proposal and voting contract.
- `IIS_INVESTMENT_SPEC.md` — Investment & Royalty Specification for creative/art and early-contributor parameters.

## Core Principles

1. **No Investor Control:** Investors/early supporters receive royalty accounting units (bps/SAU claims), but zero voting rights.
2. **Early Adopter Bonus:** The first 100 minters/investors get 2.0x royalty multiplier, next 1,000 get 1.5x (per IIS spec).
3. **Transparency (Opt-in):** Participants can choose public attribution ("Hall of Fame").
4. **Anti-Monopoly Cap:** Max 50% royalties per entity.
5. **Z6 Enforcement:** TGO Multi-Sig can freeze projects violating Z6 rules.
6. **No Referral Fees:** The code contains no logic for affiliate payouts.
7. **No Speculative Coin:** SAU is a stable accounting unit (Fiat/SDR + TEE compute-credit reserve basket); no public AMM or order book.

## License & Trademarks

- Specifications and contracts: ITS Public License v1.2.0 (see `../LICENSE.md`)
- Concept texts: CC0-1.0
- Names "ITS", "TGO", "Aura", "Z6": trademarks of The ITS Collective; no trademark license granted.

See `../NOTICE.md` for licensor identification, Core Intent, and contract addresses.
