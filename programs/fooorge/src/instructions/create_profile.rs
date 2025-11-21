use anchor_lang::prelude::*;
use crate::state::*;

#[derive(Accounts)]
#[instruction(handle: String, bio: String)]
pub struct CreateProfile<'info> {
    #[account(
        init,
        seeds = [b"profile", authority.key().as_ref()],
        bump,
        payer = authority,
        space = 8 + 32 + (4 + handle.len()) + (4 + bio.len()) + 4 + 1
    )]
    pub profile: Account<'info, Profile>,
    
    #[account(
        init,
        seeds = [b"revenue_vault", authority.key().as_ref()],
        bump,
        payer = authority,
        space = 8 + 32 + 8 + 8 + 1
    )]
    pub revenue_vault: Account<'info, RevenueVault>,

    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

pub fn create_profile(ctx: Context<CreateProfile>, handle: String, bio: String) -> Result<()> {
    let profile = &mut ctx.accounts.profile;
    profile.authority = ctx.accounts.authority.key();
    profile.handle = handle;
    profile.bio = bio;
    profile.tier_count = 0;
    profile.bump = ctx.bumps.profile;
    
    let revenue_vault = &mut ctx.accounts.revenue_vault;
    revenue_vault.authority = ctx.accounts.authority.key();
    revenue_vault.total_revenue = 0;
    revenue_vault.current_balance = 0;
    revenue_vault.bump = ctx.bumps.revenue_vault;
    
    emit!(ProfileCreated {
        authority: profile.authority,
        handle: profile.handle.clone(),
    });
    
    Ok(())
}

#[event]
pub struct ProfileCreated {
    pub authority: Pubkey,
    pub handle: String,
}
