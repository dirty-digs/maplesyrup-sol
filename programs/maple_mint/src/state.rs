use anchor_lang::prelude::*;

/// Maple syrup grade per Canadian Food Inspection Agency
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SyrupGrade {
    /// Canada No. 1 -- Golden, Delicate Taste
    GoldenDelicate = 0,
    /// Canada No. 1 -- Amber, Rich Taste
    AmberRich = 1,
    /// Canada No. 1 -- Dark, Robust Taste
    DarkRobust = 2,
    /// Canada No. 1 -- Very Dark, Strong Taste
    VeryDarkStrong = 3,
    /// Canada No. 2 -- Processing Grade (bulk commercial)
    Processing = 4,
    /// Canada No. 3 -- Substandard (below retail threshold)
    Substandard = 5,
}

impl SyrupGrade {
    pub fn from_u8(val: u8) -> Option<Self> {
        match val {
            0 => Some(Self::GoldenDelicate),
            1 => Some(Self::AmberRich),
            2 => Some(Self::DarkRobust),
            3 => Some(Self::VeryDarkStrong),
            4 => Some(Self::Processing),
            5 => Some(Self::Substandard),
            _ => None,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::GoldenDelicate => "No.1 Golden Delicate",
            Self::AmberRich => "No.1 Amber Rich",
            Self::DarkRobust => "No.1 Dark Robust",
            Self::VeryDarkStrong => "No.1 Very Dark Strong",
            Self::Processing => "No.2 Processing",
            Self::Substandard => "No.3 Substandard",
        }
    }
}

/// Producer account -- registered maple syrup producer
#[account]
pub struct Producer {
    /// Wallet authority for this producer
    pub authority: Pubkey,
    /// Producer name (max 64 chars)
    pub name: String,
    /// Region of operation (e.g. "Quebec", "Ontario")
    pub region: String,
    /// Total batches minted by this producer
    pub batch_count: u64,
    /// Registration timestamp
    pub registered_at: i64,
    /// Bump seed for PDA
    pub bump: u8,
}

impl Producer {
    pub const MAX_NAME_LEN: usize = 64;
    pub const MAX_REGION_LEN: usize = 32;
    // discriminator(8) + pubkey(32) + string_prefix(4) + name(64) + string_prefix(4) + region(32) + u64(8) + i64(8) + u8(1)
    pub const SPACE: usize = 8 + 32 + 4 + Self::MAX_NAME_LEN + 4 + Self::MAX_REGION_LEN + 8 + 8 + 1;
}

/// Batch token -- represents a single batch of maple syrup
#[account]
pub struct BatchToken {
    /// The producer who minted this batch
    pub producer: Pubkey,
    /// Human-readable batch name (e.g. "Lot 47", "Spring Dark 2025")
    pub batch_name: String,
    /// Associated SPL token mint
    pub mint: Pubkey,
    /// Current owner
    pub owner: Pubkey,
    /// Syrup grade (0-3)
    pub grade: u8,
    /// Whether grade has been attested by oracle
    pub grade_attested: bool,
    /// Volume in liters
    pub volume_liters: u32,
    /// Harvest season (e.g. "Spring 2026")
    pub harvest_season: String,
    /// Lot identifier from the producer
    pub lot_id: String,
    /// FPAQ/PPAQ federation lot ID (empty if non-Quebec)
    pub federation_lot_id: String,
    /// Parent batch pubkey if this was created by a split
    pub parent_batch: Option<Pubkey>,
    /// Mint timestamp
    pub minted_at: i64,
    /// Number of transfers (provenance depth)
    pub transfer_count: u16,
    /// Bump seed for PDA
    pub bump: u8,
}

impl BatchToken {
    pub const MAX_BATCH_NAME_LEN: usize = 32;
    pub const MAX_SEASON_LEN: usize = 16;
    pub const MAX_LOT_LEN: usize = 32;
    pub const MAX_FED_LOT_LEN: usize = 32;
    // discriminator(8) + producer(32) + string_prefix(4) + batch_name(32)
    // + mint(32) + owner(32) + grade(1) + attested(1) + volume(4)
    // + string_prefix(4) + season(16) + string_prefix(4) + lot_id(32)
    // + string_prefix(4) + federation_lot_id(32) + option_tag(1) + pubkey(32) parent_batch
    // + i64(8) + u16(2) + u8(1)
    pub const SPACE: usize = 8 + 32 + 4 + Self::MAX_BATCH_NAME_LEN
        + 32 + 32 + 1 + 1 + 4
        + 4 + Self::MAX_SEASON_LEN + 4 + Self::MAX_LOT_LEN
        + 4 + Self::MAX_FED_LOT_LEN + 1 + 32
        + 8 + 2 + 1;
}

/// Provenance record -- logs each transfer in the batch's custody chain
#[account]
pub struct ProvenanceRecord {
    /// The batch this record belongs to
    pub batch: Pubkey,
    /// Transfer index in the chain
    pub index: u16,
    /// Previous owner
    pub from: Pubkey,
    /// New owner
    pub to: Pubkey,
    /// Transfer timestamp
    pub timestamp: i64,
    /// Bump seed
    pub bump: u8,
}

impl ProvenanceRecord {
    // discriminator(8) + batch(32) + index(2) + from(32) + to(32) + timestamp(8) + bump(1)
    pub const SPACE: usize = 8 + 32 + 2 + 32 + 32 + 8 + 1;
}

/// Global config -- protocol settings
#[account]
pub struct Config {
    /// Protocol admin
    pub admin: Pubkey,
    /// Grade oracle signer
    pub oracle: Pubkey,
    /// Protocol treasury for fees
    pub treasury: Pubkey,
    /// Staking pool for fee distribution
    pub staking_pool: Pubkey,
    /// Whether minting is paused
    pub paused: bool,
    /// Bump seed
    pub bump: u8,
}

impl Config {
    // discriminator(8) + admin(32) + oracle(32) + treasury(32) + staking_pool(32) + bool(1) + bump(1)
    pub const SPACE: usize = 8 + 32 + 32 + 32 + 32 + 1 + 1;
}
