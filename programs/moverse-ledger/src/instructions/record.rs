use anchor_lang::prelude::*;
use anchor_lang::system_program::{self, Transfer};

use crate::constants::{EVENT_VERSION, MAX_FEE_LAMPORTS, TREASURY};
use crate::error::LedgerError;
use crate::events::LedgerEntry;
use crate::state::Action;

#[derive(Accounts)]
pub struct Record<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(mut, address = TREASURY @ LedgerError::InvalidTreasury)]
    pub treasury: SystemAccount<'info>,

    /// CHECK: Only its address is read and written to the event.
    pub pool: Option<UncheckedAccount<'info>>,

    pub system_program: Program<'info, System>,
}

pub fn handle_record(ctx: Context<Record>, action: Action, amount: u64, fee: u64) -> Result<()> {
    require!(fee > 0, LedgerError::ZeroFee);
    require!(fee <= MAX_FEE_LAMPORTS, LedgerError::FeeTooHigh);

    system_program::transfer(
        CpiContext::new(
            ctx.accounts.system_program.key(),
            Transfer {
                from: ctx.accounts.user.to_account_info(),
                to: ctx.accounts.treasury.to_account_info(),
            },
        ),
        fee,
    )?;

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
        fee,
        slot: clock.slot,
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}
