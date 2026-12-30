use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ProvenanceToken {
    pub version: String,
    pub content_hash: String,
    pub creator_commitment: String,
    pub policy_hash: String,
    pub created_at: u64,
    pub epoch: u64,
    pub usage_class: UsageClass,
    pub signature: Option<String>,
    pub signer_pubkey: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct UsageMarker {
    pub version: String,
    pub content_hash: String,
    pub provenance_hash: String,
    pub operator_commitment: String,
    pub usage_class: UsageClass,
    pub token_count: u64,
    pub epoch: u64,
    pub evidence_hash: String,
    pub timestamp: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ViolationMarker {
    pub version: String,
    pub marker_id: String,
    pub target_operator: String,
    pub violation_class: ViolationClass,
    pub policy_reference: String,
    pub quorum_signatures: Vec<String>,
    pub time_lock: u64,
    pub evidence_hashes: Vec<String>,
    pub issued_at: u64,
    pub status: MarkerStatus,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct RemediationMarker {
    pub marker_id: String,
    pub related_violation: String,
    pub evidence_hash: String,
    pub timestamp: u64,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UsageClass {
    Training,
    Inference,
    Redistribution,
    Derivative,
    Research,
    NonCommercial,
    Commercial,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ViolationClass {
    UnauthorizedTraining,
    UnauthorizedRedistribution,
    PolicyBypass,
    ProvenanceFalsification,
    NonCooperation,
    RepeatedViolation,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MarkerStatus {
    UnderReview,
    Active,
    Remediated,
    Revoked,
}
