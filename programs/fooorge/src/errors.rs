use anchor_lang::prelude::*;

#[error_code]
pub enum FooorgeError {
    #[msg("Tier is sold out")]
    TierSoldOut,
    #[msg("No revenue to claim")]
    NoRevenueToClaim,
}
