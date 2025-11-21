use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::FooorgeError;

#[derive(Accounts)]
pub struct ClaimRevenue<'info> {
    #[account(
        mut,
        seeds = [b"revenue_vault", authority.key().as_ref()],
        bump = revenue_vault.bump,
        has_one = authority,
    )]
    pub revenue_vault: Account<'info, RevenueVault>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

pub fn claim_revenue(ctx: Context<ClaimRevenue>) -> Result<()> {
    let revenue_vault = &mut ctx.accounts.revenue_vault;
    let amount = revenue_vault.current_balance;
    
    require!(amount > 0, FooorgeError::NoRevenueToClaim);
    
    // Transfer from vault to streamer
    let authority_key = ctx.accounts.authority.key();
    let seeds = &[
        b"revenue_vault",
        authority_key.as_ref(),
        &[revenue_vault.bump],
    ];
    let _signer = &[&seeds[..]];

    **revenue_vault.to_account_info().try_borrow_mut_lamports()? -= amount;
    **ctx.accounts.authority.to_account_info().try_borrow_mut_lamports()? += amount;
    
    revenue_vault.current_balance = 0;
    
    emit!(RevenueClaimed {
        streamer: ctx.accounts.authority.key(),
        amount,
    });

    Ok(())
}

#[event]
pub struct RevenueClaimed {
    pub streamer: Pubkey,
    pub amount: u64,
}
