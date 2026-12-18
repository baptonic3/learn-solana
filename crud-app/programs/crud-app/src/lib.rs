use anchor_lang::prelude::*;

declare_id!("FGbC23CwF4SPEjxJUFSc7dshwhYj2Unu5VScxte4xv8L");

#[program]
pub mod crud_app {
    use super::*;

    pub fn create(ctx: Context<Create>, title: String, message: String) -> Result<()> {
        let journal_entry = &mut ctx.accounts.journal_entry;
        journal_entry.owner = ctx.accounts.owner.key();
        journal_entry.title = title;
        journal_entry.mesasge = message;
        
        Ok(())
    }

    pub fn update(_ctx: Context<Update>, _title: String, _message: String) -> Result<()> {
        Ok(())
    }

    pub fn delete(ctx: Context<Delete>, _title: String, message: String) -> Result<()> {
        let journal_entry = &mut ctx.accounts.journal_entry;
        journal_entry.mesasge = message;

        Ok(())
    }
}

#[derive(Accounts)]
#[instruction(title: String)]
pub struct Create<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        init,
        payer = owner,
        space = 8 + Journal::INIT_SPACE,
        seeds = [title.as_bytes(), owner.key().as_ref()],
        bump
    )]
    pub journal_entry: Account<'info, Journal>,

    pub system_program: Program<'info, System> 
}

#[derive(Accounts)]
#[instruction(title: String)]
pub struct Update<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        mut,
        seeds = [title.as_bytes(), owner.key().as_ref()],
        bump,
        realloc =  8 + Journal::INIT_SPACE,
        realloc::payer = owner,
        realloc::zero = true,
    )]
    pub journal_entry: Account<'info, Journal>,

    pub system_program: Program<'info, System> 
}

#[derive(Accounts)]
#[instruction(title: String)]
pub struct Delete<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        mut,
        seeds = [title.as_bytes(), owner.key().as_ref()],
        bump,
        close = owner,
    )]
    pub journal_entry: Account<'info, Journal>,

    pub system_program: Program<'info, System> 
}

#[account]
#[derive(InitSpace)]
pub struct Journal {
    pub owner: Pubkey,
    #[max_len(50)]
    pub title: String,
    #[max_len(200)]
    pub mesasge: String,
}