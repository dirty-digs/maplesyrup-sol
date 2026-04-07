use anchor_lang::prelude::*;
use crate::state::{BatchToken, Config, SyrupGrade};
use crate::errors::MapleError;

#[derive(Accounts)]
pub struct AttestGrade<'info> {
    /// The oracle signer
    pub oracle: Signer<'info>,

    #[account(
        seeds = [b"config"],
        bump = config.bump,
        has_one = oracle @ MapleError::UnauthorizedOracle,
    )]
    pub config: Account<'info, Config>,

    #[account(mut)]
    pub batch: Account<'info, BatchToken>,
}

pub fn handler(
    ctx: Context<AttestGrade>,
    grade: u8,
) -> Result<()> {
    require!(SyrupGrade::from_u8(grade).is_some(), MapleError::InvalidGrade);
    require!(!ctx.accounts.batch.grade_attested, MapleError::AlreadyAttested);

    let batch = &mut ctx.accounts.batch;
    batch.grade = grade;
    batch.grade_attested = true;

    let grade_label = SyrupGrade::from_u8(grade).unwrap().label();
    msg!("Grade attested: {}", grade_label);

    Ok(())
}
