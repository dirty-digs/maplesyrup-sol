use anchor_lang::prelude::*;

declare_id!("4y2j2cAZvcKTFceMnHo4ddNpsuWNSANp567UBp3vyLNt");

pub mod state;
pub mod instructions;
pub mod errors;

use instructions::*;

#[program]
pub mod maple_mint {
    use super::*;

    /// Initialize global config with oracle and treasury
    pub fn initialize_config(ctx: Context<InitializeConfig>) -> Result<()> {
        instructions::initialize_config::handler(ctx)
    }

    /// Register a new maple syrup producer
    pub fn register_producer(
        ctx: Context<RegisterProducer>,
        name: String,
        region: String,
    ) -> Result<()> {
        instructions::register_producer::handler(ctx, name, region)
    }

    /// Mint a new batch token with metadata
    pub fn mint_batch(
        ctx: Context<MintBatch>,
        batch_name: String,
        grade: u8,
        volume_liters: u32,
        harvest_season: String,
        lot_id: String,
        federation_lot_id: String,
    ) -> Result<()> {
        instructions::mint_batch::handler(ctx, batch_name, grade, volume_liters, harvest_season, lot_id, federation_lot_id)
    }

    /// Record a grade attestation from the oracle
    pub fn attest_grade(
        ctx: Context<AttestGrade>,
        grade: u8,
    ) -> Result<()> {
        instructions::attest_grade::handler(ctx, grade)
    }

    /// Transfer batch token with 1.5% fee split (records provenance)
    pub fn transfer_batch(
        ctx: Context<TransferBatch>,
        sale_price_lamports: u64,
    ) -> Result<()> {
        instructions::transfer_batch::handler(ctx, sale_price_lamports)
    }

    /// Split a batch into parent (reduced) + child (new portion)
    pub fn split_batch(
        ctx: Context<SplitBatch>,
        child_name: String,
        child_volume_liters: u32,
    ) -> Result<()> {
        instructions::split_batch::handler(ctx, child_name, child_volume_liters)
    }
}
