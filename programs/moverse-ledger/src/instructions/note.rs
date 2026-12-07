use anchor_lang::prelude::*;

use crate::constants::EVENT_VERSION;
use crate::events::LedgerEntry;
use crate::state::Action;

#[derive(Accounts)]
pub struct Note<'info> {
    pub user: Signer<'info>,

    /// CHECK: Only its address is read and written to the event.
    pub pool: Option<UncheckedAccount<'info>>,
}

pub fn handle_note(ctx: Context<Note>, action: Action, amount: u64) -> Result<()> {
    let clock = Clock::get()?;
    emit!(LedgerEntry {
        version: EVENT_VERSION,
        action,
        user: ctx.accounts.user.key(),
        pool: ctx
            .accounts
            .pool
            .as_ref()
            .map(|p| p.key())
            .unwrap_or_default(),
        amount,
        fee: 0,
        slot: clock.slot,
        timestamp: clock.unix_timestamp,
    });
    Ok(())
}
