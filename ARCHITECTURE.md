# Fooorge Program Architecture

This document provides a detailed technical overview of the Fooorge streamer monetization program on Solana.

## 1. Overview
Fooorge is a decentralized platform that allows streamers to monetize their audience through tiered memberships. The program handles profile creation, tier management, purchasing (minting), and revenue distribution.

**Key Features:**
- **Streamer Profiles:** On-chain identity for content creators.
- **Monetization Tiers:** Customizable membership levels (e.g., "VIP", "Superfan") with set prices and supplies.
- **Revenue Sharing:** Automatic 97/3 split between streamers and the platform.
- **Trustless Claims:** Revenue is stored in a program-controlled vault (PDA) that only the streamer can claim.

## 2. Account Structure & PDAs

The program uses **Program Derived Addresses (PDAs)** to deterministically manage state and ownership.

### Profile (`state/profile.rs`)
Represents a streamer's identity.
- **Seeds:** `[b"profile", authority_pubkey]`
- **Data:**
    - `authority`: The streamer's wallet address.
    - `handle`: Unique username.
    - `bio`: Short description.
    - `tier_count`: Number of tiers created (used for tracking).

### Tier (`state/tier.rs`)
Represents a specific membership level.
- **Seeds:** `[b"tier", profile_pubkey, name_bytes]`
- **Data:**
    - `authority`: The streamer's wallet.
    - `profile`: Link to the parent Profile account.
    - `name`: Name of the tier (e.g., "Gold").
    - `price`: Cost in lamports.
    - `max_supply`: Maximum number of memberships available.
    - `current_supply`: Number of memberships sold.

### TierNFT (`state/tier.rs`)
Represents a user's proof of purchase. This acts as a "receipt" or "ticket".
- **Seeds:** `[b"tier_nft", tier_pubkey, buyer_pubkey]`
- **Data:**
    - `owner`: The buyer's wallet.
    - `tier`: The Tier account this belongs to.
    - **Note:** This PDA ensures a user can only buy a specific tier once (unless we add logic to allow multiples).

### RevenueVault (`state/revenue_vault.rs`)
A secure vault holding the streamer's earnings.
- **Seeds:** `[b"revenue_vault", streamer_authority_pubkey]`
- **Data:**
    - `authority`: The streamer who owns the funds.
    - `total_revenue`: Lifetime earnings.
    - `current_balance`: Claimable balance.
- **Mechanism:** This is a PDA, meaning only the program can sign to move funds out of it.

## 3. Instructions & Logic

### `create_profile`
- **Inputs:** `handle`, `bio`
- **Logic:**
    1.  Initializes the `Profile` PDA.
    2.  Initializes the `RevenueVault` PDA immediately. This ensures every profile has a destination for funds.

### `create_tier`
- **Inputs:** `name`, `price`, `max_supply`
- **Logic:**
    1.  Verifies the signer is the profile authority.
    2.  Initializes the `Tier` PDA using the profile and name as seeds.
    3.  Increments the `tier_count` on the Profile.

### `purchase_tier`
- **Inputs:** None (context provides accounts)
- **Logic:**
    1.  **Supply Check:** Ensures `current_supply < max_supply`.
    2.  **Fee Calculation:**
        - Platform Fee: 3% of price.
        - Streamer Share: 97% of price.
    3.  **Transfers:**
        - Transfers platform fee directly to the hardcoded `PLATFORM_WALLET`.
        - Transfers streamer share to the `RevenueVault` PDA.
    4.  **Minting:** Initializes the `TierNFT` PDA for the buyer.
    5.  **State Update:** Increments `current_supply` on the Tier and updates `total_revenue`/`current_balance` on the RevenueVault.

### `claim_revenue`
- **Inputs:** None
- **Logic:**
    1.  **Check Balance:** Ensures `current_balance > 0`.
    2.  **Transfer:** The program signs (using PDA seeds) to transfer lamports from the `RevenueVault` to the streamer's wallet.
    3.  **Reset:** Sets `current_balance` to 0.

## 4. Project Structure (Refactored)

The codebase is modularized for maintainability:

- **`lib.rs`**: The entry point. It defines the program ID and routes instructions to their handlers.
- **`constants.rs`**: Stores global constants like the `PLATFORM_WALLET`.
- **`errors.rs`**: Centralized custom error codes (`TierSoldOut`, `NoRevenueToClaim`).
- **`state/`**: Contains account struct definitions (`profile.rs`, `tier.rs`, `revenue_vault.rs`).
- **`instructions/`**: Contains the business logic and `Context` validation for each instruction.

## 5. Security Considerations

- **Checked Arithmetic:** All math operations use `checked_add`, `checked_sub`, etc., to prevent integer overflow/underflow vulnerabilities.
- **Access Control:**
    - `has_one = authority`: Ensures only the owner can modify their profile or tiers.
    - `seeds`: Strict seed constraints ensure accounts cannot be faked or spoofed.
- **Platform Wallet:** The platform fee destination is hardcoded and verified via constraint (`constraint = platform_wallet.key() == PLATFORM_WALLET`) to prevent manipulation.
