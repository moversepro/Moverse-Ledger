//! Moverse Ledger
//!
//! Records every action taken through Moverse as an on-chain event and routes the
//! platform fee to the Moverse treasury in the same instruction. The program holds no
//! funds, keeps no state, and can only pay the treasury address fixed in this source.

use anchor_lang::prelude::*;

pub mod constants;
pub mod error;
pub mod events;
pub mod instructions;
pub mod state;

use instructions::*;
use state::Action;

declare_id!("8WLC56L3bSPZ7G21cVSznGAQGYu7kqurfL47Zg3qAiae");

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

    /// Pays the platform fee for an action to the treasury and records the action.
    pub fn record(ctx: Context<Record>, action: Action, amount: u64, fee: u64) -> Result<()> {
        instructions::record::handle_record(ctx, action, amount, fee)
    }

    /// Records an action that carries no fee.
    pub fn note(ctx: Context<Note>, action: Action, amount: u64) -> Result<()> {
        instructions::note::handle_note(ctx, action, amount)
    }
}
