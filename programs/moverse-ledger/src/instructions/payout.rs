use anchor_lang::prelude::*;

use super::transfer_lamports;
use crate::constants::{EVENT_VERSION, MAX_PAYOUT_LAMPORTS, TREASURY};
use crate::error::LedgerError;
use crate::events::PayoutMade;
use crate::state::PayoutKind;

#[derive(Accounts)]
pub struct Payout<'info> {
    #[account(mut, address = TREASURY @ LedgerError::InvalidTreasury)]
    pub treasury: Signer<'info>,

    #[account(mut)]
    pub recipient: SystemAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handle_payout(ctx: Context<Payout>, kind: PayoutKind, amount: u64) -> Result<()> {
    require!(amount > 0, LedgerError::ZeroAmount);
    require!(amount <= MAX_PAYOUT_LAMPORTS, LedgerError::AmountTooHigh);

    let accounts = &ctx.accounts;
    transfer_lamports(
        &accounts.system_program,
        accounts.treasury.to_account_info(),
        accounts.recipient.to_account_info(),
        amount,
    )?;

    let clock = Clock::get()?;
    emit!(PayoutMade {
        version: EVENT_VERSION,
        kind,
        recipient: accounts.recipient.key(),
        amount,
        slot: clock.slot,
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}
