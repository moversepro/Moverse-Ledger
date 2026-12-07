use anchor_lang::prelude::*;

/// Moverse treasury. The only account the program can pay.
pub const TREASURY: Pubkey = pubkey!("BkKQ6hS4nHF1FXbmkTuVB8kK8MKSGgxYtvptWmqGMVRS");

/// Upper bound on a single fee payment (10 SOL).
pub const MAX_FEE_LAMPORTS: u64 = 10_000_000_000;

/// Version of the event layout emitted by this program.
pub const EVENT_VERSION: u8 = 1;
