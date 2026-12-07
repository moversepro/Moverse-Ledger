use anchor_lang::prelude::*;

use crate::state::{Action, PayoutKind};

/// Emitted once for every recorded action.
#[event]
pub struct LedgerEntry {
    pub version: u8,
    pub action: Action,
    pub user: Pubkey,
    /// Pool the action touched, or the default key when there is none.
    pub pool: Pubkey,
    /// Value moved by the action, in lamports.
    pub volume: u64,
    /// Total fee paid by the user, in lamports.
    pub fee: u64,
    /// Part of the fee paid to the platform wallet, in lamports.
    pub platform_fee: u64,
    /// Part of the fee paid to the treasury, in lamports.
    pub treasury_fee: u64,
    pub slot: u64,
    pub timestamp: i64,
}

/// Emitted for every subscription payment.
#[event]
pub struct SubscriptionPaid {
    pub version: u8,
    pub user: Pubkey,
    pub plan: u8,
    pub months: u16,
    /// Price paid to the platform wallet, in lamports.
    pub price: u64,
    pub slot: u64,
    pub timestamp: i64,
}

/// Emitted for every payout from the treasury.
#[event]
pub struct PayoutMade {
    pub version: u8,
    pub kind: PayoutKind,
    pub recipient: Pubkey,
    /// Amount paid, in lamports.
    pub amount: u64,
    pub slot: u64,
    pub timestamp: i64,
}
