use anchor_lang::prelude::*;

#[account]
pub struct Tier {
    pub authority: Pubkey,
    pub profile: Pubkey,
    pub name: String,
    pub price: u64,
    pub max_supply: u32,
    pub current_supply: u32,
    pub bump: u8,
}

#[account]
pub struct TierNFT {
    pub owner: Pubkey,
    pub tier: Pubkey,
    pub bump: u8,
}
