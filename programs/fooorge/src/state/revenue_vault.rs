use anchor_lang::prelude::*;

#[account]
pub struct RevenueVault {
    pub authority: Pubkey,
    pub total_revenue: u64,
    pub current_balance: u64,
    pub bump: u8,
}
