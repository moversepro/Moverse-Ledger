use anchor_lang::prelude::*;

use super::transfer_lamports;
use crate::constants::{EVENT_VERSION, MAX_FEE_LAMPORTS, PLATFORM, TREASURY};
use crate::error::LedgerError;
use crate::events::LedgerEntry;
use crate::state::Action;

#[derive(Accounts)]
pub struct Record<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(mut, address = PLATFORM @ LedgerError::InvalidPlatform)]
    pub platform: SystemAccount<'info>,

    #[account(mut, address = TREASURY @ LedgerError::InvalidTreasury)]
    pub treasury: Option<SystemAccount<'info>>,

    /// CHECK: Only its address is read and written to the event.
    pub pool: Option<UncheckedAccount<'info>>,

    pub system_program: Program<'info, System>,
}

pub fn handle_record(
    ctx: Context<Record>,
    action: Action,
    volume: u64,
    fee: u64,
    treasury_fee: u64,
) -> Result<()> {
    require!(fee > 0, LedgerError::ZeroFee);
    require!(fee <= MAX_FEE_LAMPORTS, LedgerError::FeeTooHigh);
    require!(treasury_fee <= fee, LedgerError::ShareExceedsFee);

    let accounts = &ctx.accounts;
    let platform_fee = fee - treasury_fee;

    if platform_fee > 0 {
        transfer_lamports(
            &accounts.system_program,
            accounts.user.to_account_info(),
            accounts.platform.to_account_info(),
            platform_fee,
        )?;
    }

    if treasury_fee > 0 {
        let treasury = accounts
            .treasury
            .as_ref()
            .ok_or(LedgerError::MissingTreasury)?;
        transfer_lamports(
            &accounts.system_program,
            accounts.user.to_account_info(),
            treasury.to_account_info(),
            treasury_fee,
        )?;
    }

    let clock = Clock::get()?;
    emit!(LedgerEntry {
        version: EVENT_VERSION,
        action,
        user: accounts.user.key(),
        pool: accounts.pool.as_ref().map(|p| p.key()).unwrap_or_default(),
        volume,
        fee,
        platform_fee,
        treasury_fee,
        slot: clock.slot,
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}
