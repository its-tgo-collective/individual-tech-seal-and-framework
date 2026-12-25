use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Z6Policy(pub u32);

impl Z6Policy {
    pub const NON_COMMERCIAL_READ: u32 = 1 << 0;
    pub const RESEARCH_MOD: u32 = 1 << 1;
    pub const COMMERCIAL_USE: u32 = 1 << 2;
    pub const COMMERCIAL_REDISTRIBUTION: u32 = 1 << 3;
    pub const DERIVATIVES: u32 = 1 << 4;
    pub const PROHIBIT_AI_TRAINING: u32 = 1 << 5;
    pub const PROHIBIT_SCRAPING: u32 = 1 << 6;
    pub const REQUIRE_CANARY: u32 = 1 << 7;

    pub const DEFAULT_CREATOR: Z6Policy = Z6Policy(
        Self::NON_COMMERCIAL_READ
            | Self::RESEARCH_MOD
            | Self::COMMERCIAL_USE
            | Self::PROHIBIT_AI_TRAINING
            | Self::PROHIBIT_SCRAPING
            | Self::REQUIRE_CANARY,
    );

    pub fn has(&self, bit: u32) -> bool {
        self.0 & bit != 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UsageClass {
    NonCommercial,
    Research,
    Commercial,
    AiTraining,
    AiInference,
    Redistribution,
    Derivative,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoyaltySplit {
    pub creator_bps: u16,
    pub contributors_bps: u16,
    pub treasury_bps: u16,
}

impl RoyaltySplit {
    pub fn validate(&self) -> Result<(), String> {
        let total = self.creator_bps as u32
            + self.contributors_bps as u32
            + self.treasury_bps as u32;
        if total != 10_000 {
            return Err(format!(
                "royalty split must sum to 10000 bps, got {}",
                total
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsagePolicy {
    pub anti_ai: bool,
    pub commercial_contract_required: bool,
    pub accounting_unit: String,
    pub oracle_policy: String,
}

impl Default for UsagePolicy {
    fn default() -> Self {
        Self {
            anti_ai: true,
            commercial_contract_required: true,
            accounting_unit: "SAU".into(),
            oracle_policy: "multi_eye_quorum_2of2_rebuttable".into(),
        }
    }
}
