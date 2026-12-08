use anchor_lang::prelude::*;

/// Moverse platform wallet. Receives the platform share of every fee and all subscriptions.
#[cfg(not(feature = "devnet"))]
pub const PLATFORM: Pubkey = pubkey!("BkKQ6hS4nHF1FXbmkTuVB8kK8MKSGgxYtvptWmqGMVRS");

/// Moverse treasury. Funds cashback, referral and reward payouts, and is the only signer
/// allowed to pay them through this program.
#[cfg(not(feature = "devnet"))]
pub const TREASURY: Pubkey = pubkey!("2pEKpYafSCj3ZC2Dvuvv7tRZ7PunXpF9Z7NnbaixMFEE");

/// Devnet platform wallet, used only by builds with the `devnet` feature.
#[cfg(feature = "devnet")]
pub const PLATFORM: Pubkey = pubkey!("DrD14wAKq6W9ahW3Jt8WqhPYMgb84rx6wxsgvU8qqk54");

/// Devnet treasury, used only by builds with the `devnet` feature.
#[cfg(feature = "devnet")]
pub const TREASURY: Pubkey = pubkey!("93eDeCQ8VnMfc33JKYNHy7Um9iikjRtoC46kV2Q7VXBy");

/// Upper bound on a single fee payment (10 SOL).
pub const MAX_FEE_LAMPORTS: u64 = 10_000_000_000;

/// Upper bound on a single subscription payment (100 SOL).
pub const MAX_SUBSCRIPTION_LAMPORTS: u64 = 100_000_000_000;

/// Upper bound on a single payout (100 SOL).
pub const MAX_PAYOUT_LAMPORTS: u64 = 100_000_000_000;

/// Version of the event layouts emitted by this program.
pub const EVENT_VERSION: u8 = 1;
