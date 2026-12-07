use anchor_lang::prelude::*;

#[error_code]
pub enum LedgerError {
    #[msg("Platform account does not match the program platform wallet")]
    InvalidPlatform,
    #[msg("Treasury account does not match the program treasury")]
    InvalidTreasury,
    #[msg("Fee must be greater than zero")]
    ZeroFee,
    #[msg("Fee exceeds the maximum allowed per action")]
    FeeTooHigh,
    #[msg("Treasury share exceeds the fee")]
    ShareExceedsFee,
    #[msg("Treasury account is required when the treasury share is not zero")]
    MissingTreasury,
    #[msg("Amount must be greater than zero")]
    ZeroAmount,
    #[msg("Amount exceeds the maximum allowed")]
    AmountTooHigh,
}
