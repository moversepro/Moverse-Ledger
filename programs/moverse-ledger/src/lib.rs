//! Moverse Ledger
//!
//! Records every action taken through Moverse as an on-chain event: trading volume, the fee
//! and how it is split between the platform wallet and the treasury, subscriptions, and
//! payouts from the treasury. The program holds no funds, keeps no state, and can only pay
//! the wallets fixed in this source.

use anchor_lang::prelude::*;

pub mod constants;
pub mod error;
pub mod events;
pub mod instructions;
pub mod state;

use instructions::*;
use state::{Action, PayoutKind};

// Mainnet: vanity MVRS... (owner, Dec 2026). Devnet builds (--features devnet) keep the devnet deployment's ID.
#[cfg(not(feature = "devnet"))]
declare_id!("MVRSWPiNhrqVsSrbdCF6B3vcMF6ExvKmuUAg8ELhfry");
#[cfg(feature = "devnet")]
declare_id!("DEw316idvkd1GwbwBdVQApHSvJFaCtdk1XcVagpEsnXN");

#[cfg(not(feature = "no-entrypoint"))]
use solana_security_txt::security_txt;

#[cfg(not(feature = "no-entrypoint"))]
security_txt! {
    name: "Moverse Ledger",
    project_url: "https://moverse.pro",
    contacts: "link:https://discord.gg/7fR9RnDUJ,telegram:moversepro,twitter:@moversepro",
    policy: "https://github.com/moversepro/Moverse-Ledger/blob/main/SECURITY.md",
    preferred_languages: "en,id",
    source_code: "https://github.com/moversepro/Moverse-Ledger",
    source_release: env!("CARGO_PKG_VERSION"),
    auditors: "None"
}

#[program]
pub mod moverse_ledger {
    use super::*;

    /// Pays the fee for an action, split between the platform wallet and the treasury,
    /// and records the action.
    ///
    /// `record` and `note` ride inside the user's own transactions, which are often close to the
    /// 1232-byte limit (a Jupiter swap plus a Meteora deposit), so they use a one-byte discriminator
    /// instead of Anchor's eight. The first bytes of the other discriminators (`subscribe` 0xfe,
    /// `payout` 0x95, the IDL instruction 0x40) never start with 1 or 2.
    #[instruction(discriminator = [1])]
    pub fn record(
        ctx: Context<Record>,
        action: Action,
        volume: u64,
        fee: u64,
        treasury_fee: u64,
    ) -> Result<()> {
        instructions::record::handle_record(ctx, action, volume, fee, treasury_fee)
    }

    /// Records an action that carries no fee.
    #[instruction(discriminator = [2])]
    pub fn note(ctx: Context<Note>, action: Action, volume: u64) -> Result<()> {
        instructions::note::handle_note(ctx, action, volume)
    }

    /// Pays a subscription to the platform wallet and records it.
    pub fn subscribe(ctx: Context<Subscribe>, plan: u8, months: u16, price: u64) -> Result<()> {
        instructions::subscribe::handle_subscribe(ctx, plan, months, price)
    }

    /// Pays cashback, a referral reward or another reward from the treasury and records it.
    pub fn payout(ctx: Context<Payout>, kind: PayoutKind, amount: u64) -> Result<()> {
        instructions::payout::handle_payout(ctx, kind, amount)
    }
}
