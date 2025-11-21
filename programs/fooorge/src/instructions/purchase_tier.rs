use anchor_lang::prelude::*;
use anchor_lang::system_program;
use crate::state::*;
use crate::errors::FooorgeError;
use crate::constants::PLATFORM_WALLET;

#[derive(Accounts)]
pub struct PurchaseTier<'info> {
    #[account(
        mut,
        has_one = profile
    )]
    pub tier: Account<'info, Tier>,
    
    pub profile: Account<'info, Profile>,

    #[account(
        init,
        seeds = [b"tier_nft", tier.key().as_ref(), buyer.key().as_ref()],
        bump,
        payer = buyer,
        space = 8 + 32 + 32 + 1
    )]
    pub tier_nft: Account<'info, TierNFT>,
    
    #[account(
        mut,
        seeds = [b"revenue_vault", profile.authority.as_ref()],
        bump = revenue_vault.bump,
    )]
    pub revenue_vault: Account<'info, RevenueVault>,
    
    #[account(mut)]
    pub buyer: Signer<'info>,
    
    /// CHECK: This is the platform wallet receiving the fee.
    #[account(
        mut,
        constraint = platform_wallet.key() == PLATFORM_WALLET
    )]
    pub platform_wallet: AccountInfo<'info>,
    
    pub system_program: Program<'info, System>,
}

pub fn purchase_tier(ctx: Context<PurchaseTier>) -> Result<()> {
    let tier = &mut ctx.accounts.tier;
    
    // Check supply
    require!(tier.current_supply < tier.max_supply, FooorgeError::TierSoldOut);
    
    // Calculate splits (97% streamer, 3% platform)
    let price = tier.price;
    let platform_fee = price.checked_mul(3).unwrap().checked_div(100).unwrap();
    let streamer_amount = price.checked_sub(platform_fee).unwrap();
    
    // Transfer to platform
    let cpi_context_platform = CpiContext::new(
        ctx.accounts.system_program.to_account_info(),
        system_program::Transfer {
            from: ctx.accounts.buyer.to_account_info(),
            to: ctx.accounts.platform_wallet.to_account_info(),
        },
    );
    system_program::transfer(cpi_context_platform, platform_fee)?;
    
    // Transfer to revenue vault
    let cpi_context_vault = CpiContext::new(
        ctx.accounts.system_program.to_account_info(),
        system_program::Transfer {
            from: ctx.accounts.buyer.to_account_info(),
            to: ctx.accounts.revenue_vault.to_account_info(),
        },
    );
    system_program::transfer(cpi_context_vault, streamer_amount)?;
    
    // Update vault balance tracking
    let revenue_vault = &mut ctx.accounts.revenue_vault;
    revenue_vault.total_revenue = revenue_vault.total_revenue.checked_add(streamer_amount).unwrap();
    revenue_vault.current_balance = revenue_vault.current_balance.checked_add(streamer_amount).unwrap();

    // Create TierNFT
    let tier_nft = &mut ctx.accounts.tier_nft;
    tier_nft.owner = ctx.accounts.buyer.key();
    tier_nft.tier = tier.key();
    tier_nft.bump = ctx.bumps.tier_nft;
    
    // Update supply
    tier.current_supply += 1;
    
    emit!(TierPurchased {
        buyer: ctx.accounts.buyer.key(),
        tier: tier.key(),
        price: tier.price,
    });

    Ok(())
}

#[event]
pub struct TierPurchased {
    pub buyer: Pubkey,
    pub tier: Pubkey,
    pub price: u64,
}
