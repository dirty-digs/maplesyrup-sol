use anchor_lang::prelude::*;
use crate::state::Producer;
use crate::errors::MapleError;

#[derive(Accounts)]
#[instruction(name: String)]
pub struct RegisterProducer<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authority,
        space = Producer::SPACE,
        seeds = [b"producer", authority.key().as_ref()],
        bump,
    )]
    pub producer: Account<'info, Producer>,

    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<RegisterProducer>,
    name: String,
    region: String,
) -> Result<()> {
    require!(name.len() <= Producer::MAX_NAME_LEN, MapleError::NameTooLong);
    require!(region.len() <= Producer::MAX_REGION_LEN, MapleError::RegionTooLong);

    let producer = &mut ctx.accounts.producer;
    producer.authority = ctx.accounts.authority.key();
    producer.name = name;
    producer.region = region;
    producer.batch_count = 0;
    producer.registered_at = Clock::get()?.unix_timestamp;
    producer.bump = ctx.bumps.producer;

    msg!("Producer registered: {}", producer.name);
    Ok(())
}
