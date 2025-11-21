use anchor_lang::prelude::*;

#[account]
pub struct Profile {
    pub authority: Pubkey,
    pub handle: String,
    pub bio: String,
    pub tier_count: u32,
    pub bump: u8,
}
