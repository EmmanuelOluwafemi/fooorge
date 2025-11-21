# Fooorge User Stories

This document outlines the core user journeys for the Fooorge streamer monetization platform.

## Actors
- **Streamer (Creator):** Content creators looking to monetize their audience.
- **Viewer (Fan):** Users who want to support creators and access exclusive perks.
- **Platform:** The Fooorge system itself (collecting fees).

## Epics & Stories

### Epic 1: Profile Management

**Story 1.1: Create Streamer Profile**
> **As a** Streamer,
> **I want to** create a decentralized profile with a unique handle and bio,
> **So that** fans can recognize me and verify my identity on-chain.

*   **Acceptance Criteria:**
    *   Streamer can input a `handle` (string) and `bio` (string).
    *   A `Profile` PDA is initialized on Solana.
    *   A `RevenueVault` is automatically created for the streamer upon profile creation.
    *   The transaction fails if the wallet already has a profile (implied by seeds).

---

### Epic 2: Monetization (Tiers)

**Story 2.1: Create Membership Tier**
> **As a** Streamer,
> **I want to** create different membership tiers (e.g., "Bronze", "Gold") with specific prices and supply limits,
> **So that** I can offer varying levels of exclusivity and value to my audience.

*   **Acceptance Criteria:**
    *   Streamer can define `name`, `price` (in SOL), and `max_supply`.
    *   A `Tier` PDA is created linked to the Streamer's profile.
    *   Streamer pays the rent for the new account.
    *   The `tier_count` on the profile is incremented.

---

### Epic 3: Purchasing & Support

**Story 3.1: Purchase Membership**
> **As a** Viewer,
> **I want to** purchase a specific membership tier from a streamer,
> **So that** I can support them and prove my status as a fan.

*   **Acceptance Criteria:**
    *   Viewer pays the full tier price in SOL.
    *   **3%** of the payment is automatically routed to the Platform Wallet.
    *   **97%** of the payment is routed to the Streamer's `RevenueVault`.
    *   A `TierNFT` (receipt) PDA is minted to the Viewer's wallet.
    *   The transaction fails if the tier is sold out (`current_supply` >= `max_supply`).

---

### Epic 4: Revenue Management

**Story 4.1: Claim Earnings**
> **As a** Streamer,
> **I want to** withdraw my accumulated earnings from the vault,
> **So that** I can use the funds I've raised.

*   **Acceptance Criteria:**
    *   Streamer can view their `current_balance` in the vault.
    *   Streamer can trigger a "Claim" transaction.
    *   All funds in the `RevenueVault` are transferred to the Streamer's wallet.
    *   The vault balance is reset to 0.
    *   The transaction fails if there is no revenue to claim.
