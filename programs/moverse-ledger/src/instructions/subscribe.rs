use anchor_lang::prelude::*;

use super::transfer_lamports;
use crate::constants::{EVENT_VERSION, MAX_SUBSCRIPTION_LAMPORTS, PLATFORM};
use crate::error::LedgerError;
use crate::events::SubscriptionPaid;

#[derive(Accounts)]
pub struct Subscribe<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(mut, address = PLATFORM @ LedgerError::InvalidPlatform)]
    pub platform: SystemAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handle_subscribe(ctx: Context<Subscribe>, plan: u8, months: u16, price: u64) -> Result<()> {
    require!(price > 0 && months > 0, LedgerError::ZeroAmount);
    require!(
        price <= MAX_SUBSCRIPTION_LAMPORTS,
        LedgerError::AmountTooHigh
    );

    let accounts = &ctx.accounts;
    transfer_lamports(
        &accounts.system_program,
        accounts.user.to_account_info(),
        accounts.platform.to_account_info(),
        price,
    )?;

    let clock = Clock::get()?;
    emit!(SubscriptionPaid {
        version: EVENT_VERSION,
        user: accounts.user.key(),
        plan,
        months,
        price,
        slot: clock.slot,
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}
