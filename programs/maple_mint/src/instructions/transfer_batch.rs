use anchor_lang::prelude::*;
use anchor_lang::system_program;
use crate::state::{BatchToken, Config, Producer, ProvenanceRecord};
use crate::errors::MapleError;

/// Fee basis points (total 150 bps = 1.5%)
const TREASURY_FEE_BPS: u64 = 75;    // 0.75%
const PRODUCER_FEE_BPS: u64 = 50;    // 0.50%
const STAKING_FEE_BPS: u64 = 25;     // 0.25%
const BPS_DENOMINATOR: u64 = 10_000;

#[derive(Accounts)]
pub struct TransferBatch<'info> {
    /// Current owner (seller) -- signs to authorize the transfer
    #[account(mut)]
    pub owner: Signer<'info>,

    /// Buyer -- signs and pays the sale price + fees
    #[account(mut)]
    pub buyer: Signer<'info>,

    #[account(
        mut,
        constraint = batch.owner == owner.key() @ MapleError::NotOwner,
    )]
    pub batch: Account<'info, BatchToken>,

    /// Protocol config (holds treasury + staking_pool addresses)
    #[account(
        seeds = [b"config"],
        bump = config.bump,
    )]
    pub config: Account<'info, Config>,

    /// Treasury account receives 0.75% fee
    /// CHECK: Validated against config.treasury
    #[account(
        mut,
        constraint = treasury.key() == config.treasury @ MapleError::InvalidTreasury,
    )]
    pub treasury: UncheckedAccount<'info>,

    /// Original producer account -- needed to resolve producer authority for royalty
    #[account(
        seeds = [b"producer", producer_account.authority.as_ref()],
        bump = producer_account.bump,
        constraint = producer_account.key() == batch.producer @ MapleError::InvalidProducer,
    )]
    pub producer_account: Account<'info, Producer>,

    /// Producer's wallet receives 0.50% royalty
    /// CHECK: Validated as producer_account.authority
    #[account(
        mut,
        constraint = producer_authority.key() == producer_account.authority @ MapleError::InvalidProducer,
    )]
    pub producer_authority: UncheckedAccount<'info>,

    /// Staking pool receives 0.25% fee
    /// CHECK: Validated against config.staking_pool
    #[account(
        mut,
        constraint = staking_pool.key() == config.staking_pool @ MapleError::InvalidStakingPool,
    )]
    pub staking_pool: UncheckedAccount<'info>,

    #[account(
        init,
        payer = buyer,
        space = ProvenanceRecord::SPACE,
        seeds = [
            b"provenance",
            batch.key().as_ref(),
            &batch.transfer_count.to_le_bytes(),
        ],
        bump,
    )]
    pub provenance: Account<'info, ProvenanceRecord>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<TransferBatch>, sale_price_lamports: u64) -> Result<()> {
    let batch = &mut ctx.accounts.batch;
    let provenance = &mut ctx.accounts.provenance;

    // Calculate fee split
    let treasury_fee = sale_price_lamports
        .checked_mul(TREASURY_FEE_BPS)
        .unwrap()
        .checked_div(BPS_DENOMINATOR)
        .unwrap();
    let producer_fee = sale_price_lamports
        .checked_mul(PRODUCER_FEE_BPS)
        .unwrap()
        .checked_div(BPS_DENOMINATOR)
        .unwrap();
    let staking_fee = sale_price_lamports
        .checked_mul(STAKING_FEE_BPS)
        .unwrap()
        .checked_div(BPS_DENOMINATOR)
        .unwrap();
    let total_fees = treasury_fee + producer_fee + staking_fee;
    let seller_proceeds = sale_price_lamports
        .checked_sub(total_fees)
        .ok_or(MapleError::FeesExceedPrice)?;

    // Pay seller (sale price minus fees)
    system_program::transfer(
        CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            system_program::Transfer {
                from: ctx.accounts.buyer.to_account_info(),
                to: ctx.accounts.owner.to_account_info(),
            },
        ),
        seller_proceeds,
    )?;

    // Pay treasury (0.75%)
    system_program::transfer(
        CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            system_program::Transfer {
                from: ctx.accounts.buyer.to_account_info(),
                to: ctx.accounts.treasury.to_account_info(),
            },
        ),
        treasury_fee,
    )?;

    // Pay producer royalty (0.50%)
    system_program::transfer(
        CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            system_program::Transfer {
                from: ctx.accounts.buyer.to_account_info(),
                to: ctx.accounts.producer_authority.to_account_info(),
            },
        ),
        producer_fee,
    )?;

    // Pay staking pool (0.25%)
    system_program::transfer(
        CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            system_program::Transfer {
                from: ctx.accounts.buyer.to_account_info(),
                to: ctx.accounts.staking_pool.to_account_info(),
            },
        ),
        staking_fee,
    )?;

    // Record provenance
    provenance.batch = batch.key();
    provenance.index = batch.transfer_count;
    provenance.from = ctx.accounts.owner.key();
    provenance.to = ctx.accounts.buyer.key();
    provenance.timestamp = Clock::get()?.unix_timestamp;
    provenance.bump = ctx.bumps.provenance;

    // Transfer ownership
    batch.owner = ctx.accounts.buyer.key();
    batch.transfer_count += 1;

    msg!(
        "Batch transferred: {} -> {} | Price: {} lamports | Fees: {} treasury, {} producer, {} staking",
        provenance.from,
        provenance.to,
        sale_price_lamports,
        treasury_fee,
        producer_fee,
        staking_fee,
    );

    Ok(())
}
