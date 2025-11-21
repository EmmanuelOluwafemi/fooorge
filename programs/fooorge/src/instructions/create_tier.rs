use anchor_lang::prelude::*;
use crate::state::*;

#[derive(Accounts)]
#[instruction(name: String)]
pub struct CreateTier<'info> {
    #[account(
        init,
        seeds = [b"tier", profile.key().as_ref(), name.as_bytes()],
        bump,
        payer = authority,
        space = 8 + 32 + 32 + (4 + name.len()) + 8 + 4 + 4 + 1
    )]
    pub tier: Account<'info, Tier>,
    #[account(
        mut,
        has_one = authority,
    )]
    pub profile: Account<'info, Profile>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

pub fn create_tier(
    ctx: Context<CreateTier>,
    name: String,
    price: u64,
    max_supply: u32,
) -> Result<()> {
    let profile = &mut ctx.accounts.profile;
    let tier = &mut ctx.accounts.tier;
    
    tier.authority = ctx.accounts.authority.key();
    tier.profile = profile.key();
    tier.name = name;
    tier.price = price;
    tier.max_supply = max_supply;
    tier.current_supply = 0;
    tier.bump = ctx.bumps.tier;
    
    profile.tier_count += 1;
    
    emit!(TierCreated {
        authority: tier.authority,
        profile: tier.profile,
        name: tier.name.clone(),
        price: tier.price,
        max_supply: tier.max_supply,
    });

    Ok(())
}

#[event]
pub struct TierCreated {
    pub authority: Pubkey,
    pub profile: Pubkey,
    pub name: String,
    pub price: u64,
    pub max_supply: u32,
}
