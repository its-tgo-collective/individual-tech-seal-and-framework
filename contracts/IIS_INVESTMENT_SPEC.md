### Datei 1.3: `IIS_INVESTMENT_SPEC.md` (Neu erstellen)

# The ITS Investment & Royalty Specification (IIS)
**The Fair Risk Model for the Decentralized Creator Economy**

**Version:** 1.1.0
**Status:** Architectural Proposal
**License:** CC0 1.0 Universal (Public Domain)
**Target Audience:** Investors, Creators, System Architects

---

## 1. The Vision: Why we need a new investment model
Traditional venture capital and stock markets are structurally broken. They reward those who arrive late with the most capital, while those who take the initial, highest risk are often diluted. Furthermore, the stock market is driven by algorithmic manipulation and the concentration of voting power. 

The **ITS Investment Specification (IIS)** is designed to fix this. It is the financial engine of the ITS-TGO ecosystem. It does not aim to beat the stock market in pure, speculative returns. Instead, **it aims to be vastly superior in security, fairness, and sustainable attractiveness.**

## 2. The Core Principles

1.  **Time > Money (The Early Adopter Bonus):** Investors are ranked by the time they enter, not just the size of their investment. The first 100 investors receive a 2.0x royalty multiplier. The next 1000 receive 1.5x. Everyone after gets 1.0x. Risk is rewarded.
2.  **Security > Speculation:** Investors receive royalty tokens (profit share), but **zero voting rights**. The project can never be taken over by hostile investors.
3.  **Anti-Monopoly Cap:** No single investor or group can hold more than 50% of the total royalties.
4.  **Absolute Transparency (Opt-in):** Investors can choose to be publicly listed in the "Hall of Fame". Early supporters are recognized.
5.  **Z6 Protection:** If a founder violates the "Immutable Core Intent" (e.g., allowing AI-scraping or breaching the `.seal` format), the TGO Multi-Signature can freeze the project. Investors are protected by hardware and code.
6.  **No Referral Fees & Independent Decisions:** The IIS strictly prohibits affiliate marketing, referral bonuses, or commission-based recommendations. **Investing must remain a 100% independent decision.** The system is designed to prevent toxic "finfluencer" culture. Every investment is a pure risk assessment.

## 3. The Ecosystem Integration
The IIS is the financial layer that powers the other three repositories:
*   **The ITS:** Provides the `.seal` data container. The IP is cryptographically locked. Investors invest in a protected asset, not a promise.
*   **The TGO:** Acts as the incorruptible arbitrator. The multi-signature contract ensures no single founder can arbitrarily freeze or alter the project without consensus.
*   **The Art & NFT Protocol:** The practical application. The `ITSRoyaltyEngine` applies directly to NFT collections, allowing artists to fund their work fairly while protecting it from AI scrapers.

## 4. The Incentives & Advantages
### For the Investor:
*   **High Security:** Tied to a legally and technically protected asset (`.seal`). A hostile takeover is mathematically impossible.
*   **Early-Bird Returns:** Early belief is rewarded significantly higher, regardless of the investment size.
*   **No Manipulation:** No referral fees mean you are not being lured in by someone else's greed. Pure risk assessment.
*   **Risk Mitigation:** The 50% cap prevents whales from dumping on the project.

### For the Founder:
*   **Fair Funding:** Get capital without selling your soul. Retain 100% control.
*   **Protection:** The `.seal` and the 50% cap prevent hostile takeovers.
*   **Direct Alignment:** Success is shared. You only pay royalties when you generate revenue.

## 5. Technical Specification (The Smart Contracts)
The IIS is enforced by four interoperable Solidity contracts:
1.  `ITSRoyaltyEngine.sol`: Manages investments, Early Adopter phases, and payouts. (Pull-Payment & ReentrancyGuard).
2.  `ITSAuraRegistry.sol`: Binds the project to the founder via the Biography Fragment (Aura).
3.  `ITSPenaltyRegistry.sol`: Records Z6 violations and applies penalties.
4.  `ITSTGOGovernance.sol`: Multi-Signature wallet for TGO decisions. (Threshold 5/9).
