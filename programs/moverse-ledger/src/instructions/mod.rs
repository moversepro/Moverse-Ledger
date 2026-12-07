pub mod note;
pub mod payout;
pub mod record;
pub mod subscribe;

pub use note::*;
pub use payout::*;
pub use record::*;
pub use subscribe::*;

use anchor_lang::prelude::*;
use anchor_lang::system_program::{self, Transfer};

pub(crate) fn transfer_lamports<'info>(
    system_program: &Program<'info, System>,
    from: AccountInfo<'info>,
    to: AccountInfo<'info>,
    lamports: u64,
) -> Result<()> {
    system_program::transfer(
        CpiContext::new(system_program.key(), Transfer { from, to }),
        lamports,
    )
}
