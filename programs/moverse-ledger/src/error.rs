use anchor_lang::prelude::*;

#[error_code]
pub enum LedgerError {
    #[msg("Treasury account does not match the program treasury")]
    InvalidTreasury,
    #[msg("Fee must be greater than zero")]
    ZeroFee,
    #[msg("Fee exceeds the maximum allowed per action")]
    FeeTooHigh,
}
