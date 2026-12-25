use crate::policy::{RoyaltySplit, UsagePolicy};
use crate::trap::TrapDeclaration;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub seal_version: String,
    pub seal_id: String,
    pub work_hash: String,
    pub context_hash: String,
    pub aura_hash: String,
    pub z6_policy: u32,
    pub usage_policy: UsagePolicy,
    pub royalty_split_bps: RoyaltySplit,
    pub core_intent_hash: String,
    pub created_at: u64,
    pub min_z6_version: String,
    pub wrapped_dk: String,
    pub wrapped_dk_nonce: String,
    pub kek_salt: String,
    pub trap: Option<TrapDeclaration>,
    pub trap_hash: Option<String>,
    pub signature: Option<String>,
}

impl Manifest {
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut clone = self.clone();
        clone.signature = None;
        serde_json::to_vec(&clone).unwrap_or_default()
    }
}
