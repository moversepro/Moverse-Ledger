use anchor_lang::prelude::*;

/// Actions recorded by the ledger. New variants are only ever appended.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Open,
    Add,
    Close,
    Zap,
    Rebalance,
    Flip,
    Claim,
    Swap,
    Send,
}

/// Payouts made by the treasury. New variants are only ever appended.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum PayoutKind {
    Cashback,
    Referral,
    Reward,
}
