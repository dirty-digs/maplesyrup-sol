use anchor_lang::prelude::*;
use crate::state::Config;

#[derive(Accounts)]
pub struct InitializeConfig<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        init,
        payer = admin,
        space = Config::SPACE,
        seeds = [b"config"],
        bump,
    )]
    pub config: Account<'info, Config>,

    /// CHECK: Oracle pubkey, stored but not validated here
    pub oracle: UncheckedAccount<'info>,

    /// CHECK: Treasury pubkey, stored but not validated here
    pub treasury: UncheckedAccount<'info>,

    /// CHECK: Staking pool pubkey, stored but not validated here
    pub staking_pool: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<InitializeConfig>) -> Result<()> {
    let config = &mut ctx.accounts.config;
    config.admin = ctx.accounts.admin.key();
    config.oracle = ctx.accounts.oracle.key();
    config.treasury = ctx.accounts.treasury.key();
    config.staking_pool = ctx.accounts.staking_pool.key();
    config.paused = false;
    config.bump = ctx.bumps.config;

    msg!("Config initialized. Oracle: {}", config.oracle);
    Ok(())
}
