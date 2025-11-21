# Fooorge: Decentralized Streamer Monetization

**Fooorge** is a Solana-based platform designed to empower streamers and content creators. By leveraging the speed and low cost of the Solana blockchain, Fooorge enables creators to launch their own membership economies without relying on centralized intermediaries that take massive cuts of their earnings.

With Fooorge, creators own their relationships with their fans, and fans get verifiable, on-chain proof of their support.

## � Problem Statement

The current creator economy is broken. Streaming giants and centralized platforms act as gatekeepers, extracting **30% to 50%** of a creator's hard-earned revenue. Payouts are often delayed by weeks (Net-30 or Net-60), and creators live in constant fear of de-platforming, having no true ownership of their audience or data.

## 💡 Solution

Fooorge is a decentralized protocol that flips the script. By building on Solana, we offer:
- **Fair Monetization:** A transparent **97/3 revenue split**. Creators keep 97% of every dollar.
- **Instant Liquidity:** No more waiting for "payout day." Funds are settled instantly to the creator's vault.
- **True Ownership:** Memberships are NFTs. The creator owns the contract, and the fans own their status. No one can take that away.

## 📈 Market Fit

The global creator economy is valued at over **$100 billion**, yet the infrastructure supporting it is outdated. As streamers increasingly diversify their revenue streams beyond ad-revenue and platform subs, there is a massive demand for direct-to-fan monetization tools. Fooorge bridges the gap between the booming creator economy and the efficiency of Web3, targeting the millions of streamers who are tired of giving away half their income.

## �🚀 Features

- **Streamer Profiles**: Create a unique on-chain identity with a handle and bio.
- **Customizable Tiers**: Define membership levels (e.g., "Bronze", "Gold") with specific prices and supply limits.
- **Instant Revenue**: Earnings are routed directly to a secure, streamer-controlled vault.
- **Fair Split**: A transparent **97/3** revenue split (97% to the creator, 3% to the platform).
- **NFT Memberships**: Fans receive a unique NFT as a proof-of-purchase for their tier.

## 🏗️ Architecture

Fooorge is built on the **Anchor** framework for Solana. It uses a modular architecture with Program Derived Addresses (PDAs) to manage state securely.

<!-- ARCHITECTURE DIAGRAM START -->
<!-- TODO: Add architectural diagram here showing the relationship between Profile, Tier, TierNFT, and RevenueVault -->
<!-- ARCHITECTURE DIAGRAM END -->

For a deep dive into the technical design, account structures, and instruction logic, please read our [Architecture Guide](./ARCHITECTURE.md).

## 🛠️ Prerequisites

Before you begin, ensure you have the following installed:

- **Node.js** (v18.10.0 or higher)
- **Yarn** or **NPM**
- **Rust** & **Cargo**
- **Solana CLI** (v1.14.0 or higher)
- **Anchor CLI** (v0.29.0 or higher)

## 📦 Installation

1.  **Clone the repository:**
    ```bash
    git clone https://github.com/yourusername/fooorge.git
    cd fooorge
    ```

2.  **Install dependencies:**
    ```bash
    yarn install
    ```

3.  **Build the program:**
    ```bash
    anchor build
    ```

## 🧪 Running Tests

We have a comprehensive test suite covering all core functionality.

1.  **Start a local test validator (optional, Anchor can handle this):**
    ```bash
    solana-test-validator
    ```

2.  **Run the tests:**
    ```bash
    anchor test
    ```

    This will:
    - Spin up a local ledger.
    - Deploy the program.
    - Run the TypeScript tests in `tests/fooorge.ts`.

## 📂 Project Structure

```
fooorge/
├── programs/
│   └── fooorge/
│       ├── src/
│       │   ├── instructions/   # Business logic (create_profile, purchase_tier, etc.)
│       │   ├── state/          # Account definitions (Profile, Tier, etc.)
│       │   ├── constants.rs    # Shared constants
│       │   ├── errors.rs       # Custom error codes
│       │   └── lib.rs          # Entry point
├── tests/                      # Integration tests
├── ARCHITECTURE.md             # Technical documentation
├── USER_STORIES.md             # User journeys and acceptance criteria
└── Anchor.toml                 # Project configuration
```

## 🤝 Contributing

Contributions are welcome! Please open an issue or submit a pull request.

## 📄 License

This project is licensed under the MIT License.
