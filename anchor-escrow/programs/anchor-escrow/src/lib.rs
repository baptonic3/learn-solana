pub mod instructions;
pub mod state;
pub mod error;

use anchor_lang::prelude::*;

pub use instructions::*;
pub use state::*;

declare_id!("DZVZNeCznWeVmC5Ub77dexKQPuestimfjkYLQDuQgKgh");

#[program]
pub mod anchor_escrow {
    use super::*;

    pub fn make(ctx: Context<Make>, seed: u64, receive: u64, amount: u64) -> Result<()> {
        instructions::make::handler(ctx, seed, receive, amount)
    }

    pub fn take(ctx: Context<Take>) -> Result<()> {
        instructions::take::handler(ctx)
    }
}
