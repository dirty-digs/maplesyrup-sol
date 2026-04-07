use anchor_lang::prelude::*;
use crate::state::{Producer, BatchToken};
use crate::errors::MapleError;

/// Emitted when a batch is split into a child
#[event]
pub struct BatchSplit {
    pub parent: Pubkey,
    pub child: Pubkey,
    pub parent_remaining_liters: u32,
    pub child_liters: u32,
    pub producer: Pubkey,
    pub timestamp: i64,
}

#[derive(Accounts)]
pub struct SplitBatch<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        mut,
        constraint = parent_batch.owner == owner.key() @ MapleError::NotOwner,
    )]
    pub parent_batch: Account<'info, BatchToken>,

    #[account(
        mut,
        seeds = [b"producer", owner.key().as_ref()],
        bump = producer.bump,
    )]
    pub producer: Account<'info, Producer>,

    #[account(
        init,
        payer = owner,
        space = BatchToken::SPACE,
        seeds = [
            b"batch",
            producer.key().as_ref(),
            &producer.batch_count.to_le_bytes(),
        ],
        bump,
    )]
    pub child_batch: Account<'info, BatchToken>,

    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<SplitBatch>,
    child_name: String,
    child_volume_liters: u32,
) -> Result<()> {
    require!(child_name.len() <= BatchToken::MAX_BATCH_NAME_LEN, MapleError::BatchNameTooLong);
    let parent = &ctx.accounts.parent_batch;
    require!(child_volume_liters > 0, MapleError::SplitVolumeZero);
    require!(child_volume_liters < parent.volume_liters, MapleError::SplitVolumeExceedsParent);
    let remaining = parent.volume_liters - child_volume_liters;
    require!(remaining > 0, MapleError::SplitRemainingZero);

    let now = Clock::get()?.unix_timestamp;
    let parent_key = ctx.accounts.parent_batch.key();

    // Populate child batch -- inherits all metadata from parent
    let child = &mut ctx.accounts.child_batch;
    child.producer = ctx.accounts.parent_batch.producer;
    child.batch_name = child_name;
    child.mint = Pubkey::default();
    child.owner = ctx.accounts.owner.key();
    child.grade = ctx.accounts.parent_batch.grade;
    child.grade_attested = ctx.accounts.parent_batch.grade_attested;
    child.volume_liters = child_volume_liters;
    child.harvest_season = ctx.accounts.parent_batch.harvest_season.clone();
    child.lot_id = ctx.accounts.parent_batch.lot_id.clone();
    child.federation_lot_id = ctx.accounts.parent_batch.federation_lot_id.clone();
    child.parent_batch = Some(parent_key);
    child.minted_at = now;
    child.transfer_count = 0;
    child.bump = ctx.bumps.child_batch;

    // Reduce parent volume
    let parent = &mut ctx.accounts.parent_batch;
    parent.volume_liters = remaining;

    // Increment producer batch count
    let producer = &mut ctx.accounts.producer;
    producer.batch_count += 1;

    // Emit event for indexing -- full lineage queryable
    emit!(BatchSplit {
        parent: parent_key,
        child: ctx.accounts.child_batch.key(),
        parent_remaining_liters: remaining,
        child_liters: child_volume_liters,
        producer: ctx.accounts.parent_batch.producer,
        timestamp: now,
    });

    msg!(
        "Batch split: parent {} ({}L remaining) -> child {} ({}L)",
        parent_key,
        remaining,
        ctx.accounts.child_batch.key(),
        child_volume_liters,
    );

    Ok(())
}
