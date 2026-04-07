use anchor_lang::prelude::*;

#[error_code]
pub enum MapleError {
    #[msg("Invalid syrup grade. Must be 0-5.")]
    InvalidGrade,
    #[msg("Name too long. Max 64 characters.")]
    NameTooLong,
    #[msg("Region too long. Max 32 characters.")]
    RegionTooLong,
    #[msg("Season string too long. Max 16 characters.")]
    SeasonTooLong,
    #[msg("Lot ID too long. Max 32 characters.")]
    LotIdTooLong,
    #[msg("Volume must be greater than zero.")]
    ZeroVolume,
    #[msg("Only the oracle can attest grades.")]
    UnauthorizedOracle,
    #[msg("Grade already attested for this batch.")]
    AlreadyAttested,
    #[msg("Protocol is paused.")]
    Paused,
    #[msg("Unauthorized. Signer is not the batch owner.")]
    NotOwner,
    #[msg("Federation lot ID too long. Max 32 characters.")]
    FederationLotIdTooLong,
    #[msg("Batch name too long. Max 32 characters.")]
    BatchNameTooLong,
    #[msg("Split volume exceeds parent batch volume.")]
    SplitVolumeExceedsParent,
    #[msg("Split volume must be greater than zero.")]
    SplitVolumeZero,
    #[msg("Remaining volume after split must be greater than zero.")]
    SplitRemainingZero,
    #[msg("Treasury account does not match config.")]
    InvalidTreasury,
    #[msg("Producer account does not match batch.")]
    InvalidProducer,
    #[msg("Staking pool account does not match config.")]
    InvalidStakingPool,
    #[msg("Fees exceed the sale price.")]
    FeesExceedPrice,
}
