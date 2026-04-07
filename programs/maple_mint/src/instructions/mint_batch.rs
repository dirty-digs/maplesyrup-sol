use anchor_lang::prelude::*;
use crate::state::{Producer, BatchToken, SyrupGrade};
use crate::errors::MapleError;

#[derive(Accounts)]
pub struct MintBatch<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [b"producer", authority.key().as_ref()],
        bump = producer.bump,
        has_one = authority,
    )]
    pub producer: Account<'info, Producer>,

    #[account(
        init,
        payer = authority,
        space = BatchToken::SPACE,
        seeds = [
            b"batch",
            producer.key().as_ref(),
            &producer.batch_count.to_le_bytes(),
        ],
        bump,
    )]
    pub batch: Account<'info, BatchToken>,

    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<MintBatch>,
    batch_name: String,
    grade: u8,
    volume_liters: u32,
    harvest_season: String,
    lot_id: String,
    federation_lot_id: String,
) -> Result<()> {
    require!(batch_name.len() <= BatchToken::MAX_BATCH_NAME_LEN, MapleError::BatchNameTooLong);
    require!(SyrupGrade::from_u8(grade).is_some(), MapleError::InvalidGrade);
    require!(volume_liters > 0, MapleError::ZeroVolume);
    require!(harvest_season.len() <= BatchToken::MAX_SEASON_LEN, MapleError::SeasonTooLong);
    require!(lot_id.len() <= BatchToken::MAX_LOT_LEN, MapleError::LotIdTooLong);
    require!(federation_lot_id.len() <= BatchToken::MAX_FED_LOT_LEN, MapleError::FederationLotIdTooLong);

    let batch = &mut ctx.accounts.batch;
    batch.producer = ctx.accounts.producer.key();
    batch.batch_name = batch_name;
    batch.mint = Pubkey::default(); // Will be set when SPL token is created
    batch.owner = ctx.accounts.authority.key();
    batch.grade = grade;
    batch.grade_attested = false;
    batch.volume_liters = volume_liters;
    batch.harvest_season = harvest_season;
    batch.lot_id = lot_id;
    batch.federation_lot_id = federation_lot_id;
    batch.parent_batch = None;
    batch.minted_at = Clock::get()?.unix_timestamp;
    batch.transfer_count = 0;
    batch.bump = ctx.bumps.batch;

    let producer = &mut ctx.accounts.producer;
    producer.batch_count += 1;

    let grade_label = SyrupGrade::from_u8(grade).unwrap().label();
    msg!(
        "Batch #{} '{}' minted -- {} grade, {} liters",
        producer.batch_count - 1,
        batch.batch_name,
        grade_label,
        volume_liters,
    );

    Ok(())
}
