use anchor_lang::prelude::*;

declare_id!("6MCLsWjbSugVnP43m98wyQdbukYQT9soZdE6q7PwG5NA");

#[program]
pub mod voting_dapp {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let poll = &mut ctx.accounts.poll;
        poll.python_votes = 0;
        poll.rust_votes = 0;
        poll.javascript_votes = 0;
        Ok(())
    }

    pub fn vote_python(ctx: Context<Vote>) -> Result<()> {
        ctx.accounts.poll.python_votes += 1;
        Ok(())
    }

    pub fn vote_rust(ctx: Context<Vote>) -> Result<()> {
        ctx.accounts.poll.rust_votes += 1;
        Ok(())
    }

    pub fn vote_javascript(ctx: Context<Vote>) -> Result<()> {
        ctx.accounts.poll.javascript_votes += 1;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = user, space = 8 + 8 + 8 + 8)]
    pub poll: Account<'info, Poll>,

    #[account(mut)]
    pub user: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Vote<'info> {
    #[account(mut)]
    pub poll: Account<'info, Poll>,
}

#[account]
pub struct Poll {
    pub python_votes: u64,
    pub rust_votes: u64,
    pub javascript_votes: u64,
}
