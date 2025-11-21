use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("8x6kuJS2yZR3wFrKBAq1TqzT7yVAwaBo9PNtA8BAZp9a");

#[program]
pub mod fooorge {
    use super::*;

    pub fn create_profile(ctx: Context<CreateProfile>, handle: String, bio: String) -> Result<()> {
        instructions::create_profile(ctx, handle, bio)
    }

    pub fn create_tier(
        ctx: Context<CreateTier>,
        name: String,
        price: u64,
        max_supply: u32,
    ) -> Result<()> {
        instructions::create_tier(ctx, name, price, max_supply)
    }

    pub fn purchase_tier(ctx: Context<PurchaseTier>) -> Result<()> {
        instructions::purchase_tier(ctx)
    }

    pub fn claim_revenue(ctx: Context<ClaimRevenue>) -> Result<()> {
        instructions::claim_revenue(ctx)
    }
}
