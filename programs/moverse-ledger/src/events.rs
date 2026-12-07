use anchor_lang::prelude::*;

use crate::state::Action;

/// Emitted once for every recorded action.
#[event]
pub struct LedgerEntry {
    pub version: u8,
    pub action: Action,
    pub user: Pubkey,
    /// Pool the action touched, or the default key when there is none.
    pub pool: Pubkey,
    /// Value the action was measured on, in lamports.
    pub amount: u64,
    /// Fee paid to the treasury, in lamports.
    pub fee: u64,
    pub slot: u64,
    pub timestamp: i64,
}
