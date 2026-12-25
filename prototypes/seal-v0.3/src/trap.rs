use serde::{Deserialize, Serialize};
use sha3::{Digest, Sha3_256};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "class", rename_all = "snake_case")]
pub enum PoisonClass {
    Detection,
    Taint {
        decoy_marker: String,
    },
    TriggerBackdoor {
        trigger_phrase: String,
        marker: String,
    },
    PreferencePoison {
        target_class: String,
        poison_pairs: u32,
    },
    EmbeddingPoison {
        vector_dim: u32,
        perturb_milli: i32,
    },
}

impl Default for PoisonClass {
    fn default() -> Self {
        PoisonClass::Detection
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RequiredQuorum {
    None,
    MultiEye2of2,
    MultiEye3of5,
}

impl RequiredQuorum {
    pub fn for_class(class: &PoisonClass) -> Self {
        match class {
            PoisonClass::Detection => RequiredQuorum::None,
            PoisonClass::Taint { .. } => RequiredQuorum::None,
            PoisonClass::TriggerBackdoor { .. } => RequiredQuorum::MultiEye2of2,
            PoisonClass::EmbeddingPoison { .. } => RequiredQuorum::MultiEye2of2,
            PoisonClass::PreferencePoison { .. } => RequiredQuorum::MultiEye3of5,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TriggerCondition {
    UnauthorizedExtraction,
    PolicyViolation,
    CanaryLeak,
    AiIngestion,
    BulkExtraction,
    TriggerPhraseSeen,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ResponseMode {
    Empty,
    AttestationOnly,
    CanaryTagged,
    TaintDecoy,
    Poisoned,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwampPolicy {
    pub response_mode: ResponseMode,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrapDeclaration {
    pub seal_id: String,
    pub responder_pubkey: String,
    pub canary_hashes: Vec<String>,
    pub triggers: Vec<TriggerCondition>,
    pub poison_class: PoisonClass,
    pub required_quorum: RequiredQuorum,
    pub policy: SwampPolicy,
}

impl TrapDeclaration {
    pub fn new(
        seal_id: impl Into<String>,
        responder_pubkey_hex: String,
        canary_hashes: Vec<String>,
        poison_class: PoisonClass,
    ) -> Self {
        let required_quorum = RequiredQuorum::for_class(&poison_class);
        Self {
            seal_id: seal_id.into(),
            responder_pubkey: responder_pubkey_hex,
            canary_hashes,
            triggers: vec![
                TriggerCondition::UnauthorizedExtraction,
                TriggerCondition::PolicyViolation,
                TriggerCondition::CanaryLeak,
                TriggerCondition::AiIngestion,
                TriggerCondition::BulkExtraction,
            ],
            poison_class,
            required_quorum,
            policy: SwampPolicy {
                response_mode: ResponseMode::Poisoned,
                note: Some("managed by TGO/NFO Swamp Responder".into()),
            },
        }
    }

    pub fn declaration_hash(&self) -> String {
        let mut h = Sha3_256::new();
        h.update(b"its-trap-declaration-v3");
        h.update(serde_json::to_vec(self).unwrap_or_default());
        hex::encode(h.finalize())
    }
}
