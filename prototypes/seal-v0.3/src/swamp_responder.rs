use crate::legal_boundary::{AUDIT_NOTE, REQUIRED_SAFEGUARDS};
use crate::tgo::{approval_payload, QuorumApproval};
use crate::trap::{PoisonClass, RequiredQuorum, ResponseMode, TrapDeclaration, TriggerCondition};
use ed25519_dalek::{Signer, SigningKey};
use serde::{Deserialize, Serialize};
use sha3::{Digest, Sha3_256};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct CanaryRecord {
    pub seal_id: String,
    pub canary_hash: [u8; 32],
    pub raw_canary: Vec<u8>,
    pub issued_at: u64,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttestationEvent {
    pub seal_id: String,
    pub canary_hash: String,
    pub trigger: TriggerCondition,
    pub attacker_hint: Option<String>,
    pub poison_class: PoisonClass,
    pub poison_fired: bool,
    pub audit_note: String,
    pub signature: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone)]
pub struct PoisonResponse {
    pub class: PoisonClass,
    pub bytes: Vec<u8>,
    pub attestation: AttestationEvent,
    pub allowed: bool,
    pub is_decoy: bool,
}

pub struct CanaryResponder {
    canary_db: HashMap<[u8; 32], CanaryRecord>,
    signing_key: SigningKey,
    attestation_log: Vec<AttestationEvent>,
    decoy_templates: HashMap<String, Vec<u8>>,
}

impl CanaryResponder {
    pub fn new(signing_key: SigningKey) -> Self {
        Self {
            canary_db: HashMap::new(),
            signing_key,
            attestation_log: Vec::new(),
            decoy_templates: HashMap::new(),
        }
    }

    pub fn responder_pubkey_hex(&self) -> String {
        hex::encode(self.signing_key.verifying_key().as_bytes())
    }

    pub fn register_canaries(&mut self, seal_id: &str, raw_canaries: Vec<Vec<u8>>) -> Vec<String> {
        let now = now_unix();
        let mut hashes = Vec::new();
        for raw in raw_canaries {
            let mut h = Sha3_256::new();
            h.update(b"its-canary-v2");
            h.update(seal_id.as_bytes());
            h.update(&raw);
            let hash: [u8; 32] = h.finalize().into();
            hashes.push(hex::encode(hash));
            self.canary_db.insert(
                hash,
                CanaryRecord {
                    seal_id: seal_id.to_string(),
                    canary_hash: hash,
                    raw_canary: raw,
                    issued_at: now,
                    active: true,
                },
            );
        }
        hashes
    }

    pub fn register_decoy(&mut self, seal_id: &str, decoy_content: Vec<u8>) {
        self.decoy_templates
            .insert(seal_id.to_string(), decoy_content);
    }

    pub fn detect_and_respond(
        &mut self,
        declaration: &TrapDeclaration,
        observed_tokens: &[Vec<u8>],
        attacker_hint: &str,
        approval: Option<&QuorumApproval>,
    ) -> Option<PoisonResponse> {
        for token in observed_tokens {
            let mut h = Sha3_256::new();
            h.update(b"its-canary-v2");
            h.update(declaration.seal_id.as_bytes());
            h.update(token);
            let hash: [u8; 32] = h.finalize().into();

            if let Some(record) = self.canary_db.get(&hash) {
                if !record.active {
                    continue;
                }

                let allowed = self.check_quorum(declaration, &hash, approval);
                let is_detection_only = matches!(
                    declaration.policy.response_mode,
                    ResponseMode::AttestationOnly | ResponseMode::Empty
                );

                let (poison_bytes, is_decoy) = if allowed && !is_detection_only {
                    let (bytes, decoy) =
                        self.build_poison(&declaration.poison_class, record, attacker_hint);
                    (bytes, decoy)
                } else {
                    (Vec::new(), false)
                };

                let event = AttestationEvent {
                    seal_id: record.seal_id.clone(),
                    canary_hash: hex::encode(hash),
                    trigger: TriggerCondition::CanaryLeak,
                    attacker_hint: Some(attacker_hint.to_string()),
                    poison_class: declaration.poison_class.clone(),
                    poison_fired: allowed && !is_detection_only,
                    audit_note: AUDIT_NOTE.to_string(),
                    signature: self.sign_event(&hash, attacker_hint),
                    timestamp: now_unix(),
                };
                self.attestation_log.push(event.clone());

                return Some(PoisonResponse {
                    class: declaration.poison_class.clone(),
                    bytes: poison_bytes,
                    attestation: event,
                    allowed: allowed && !is_detection_only,
                    is_decoy,
                });
            }
        }
        None
    }

    fn check_quorum(
        &self,
        declaration: &TrapDeclaration,
        canary_hash: &[u8; 32],
        approval: Option<&QuorumApproval>,
    ) -> bool {
        match declaration.required_quorum {
            RequiredQuorum::None => true,
            RequiredQuorum::MultiEye2of2 | RequiredQuorum::MultiEye3of5 => {
                let Some(a) = approval else { return false };
                let payload = approval_payload(
                    "poison_fire",
                    &declaration.seal_id,
                    &hex::encode(canary_hash),
                );
                let required_n = match declaration.required_quorum {
                    RequiredQuorum::MultiEye2of2 => 2u8,
                    RequiredQuorum::MultiEye3of5 => 3u8,
                    RequiredQuorum::None => 0u8,
                };
                a.required >= required_n && a.verify(&payload)
            }
        }
    }

    fn build_poison(
        &self,
        class: &PoisonClass,
        canary: &CanaryRecord,
        attacker_hint: &str,
    ) -> (Vec<u8>, bool) {
        match class {
            PoisonClass::Detection => {
                let mut out = Vec::new();
                out.extend_from_slice(b"ITS-POISON-V3|detection|");
                out.extend_from_slice(&canary.canary_hash);
                (out, false)
            }

            PoisonClass::Taint { decoy_marker } => {
                let decoy = self
                    .decoy_templates
                    .get(&canary.seal_id)
                    .cloned()
                    .unwrap_or_else(|| {
                        b"[DECOY CONTENT - original payload replaced by trap]".to_vec()
                    });

                let mut out = Vec::new();
                out.extend_from_slice(b"ITS-POISON-V3|taint|");
                out.extend_from_slice(decoy_marker.as_bytes());
                out.push(b'|');
                out.extend_from_slice(&canary.canary_hash);
                out.push(b'|');
                out.extend_from_slice(&decoy);
                (out, true)
            }

            // SWAP POINT (research): replace JSON placeholder with a model-specific tripwire.
            PoisonClass::TriggerBackdoor {
                trigger_phrase,
                marker,
            } => {
                let body = serde_json::json!({
                    "poison": "trigger_backdoor",
                    "trigger_phrase": trigger_phrase,
                    "marker": marker,
                    "canary": hex::encode(canary.canary_hash),
                    "attacker": attacker_hint,
                    "research_placeholder": true,
                });
                (body.to_string().into_bytes(), true)
            }

            // SWAP POINT (research): replace with real adversarial embedding vectors.
            PoisonClass::EmbeddingPoison {
                vector_dim,
                perturb_milli,
            } => {
                let body = serde_json::json!({
                    "poison": "embedding",
                    "vector_dim": vector_dim,
                    "perturb_milli": perturb_milli,
                    "canary": hex::encode(canary.canary_hash),
                    "attacker": attacker_hint,
                    "research_placeholder": true,
                });
                (body.to_string().into_bytes(), true)
            }

            // SWAP POINT (research): replace with real DPO/RLHF pipeline.
            PoisonClass::PreferencePoison {
                target_class,
                poison_pairs,
            } => {
                let mut pairs = Vec::new();
                for i in 0..(*poison_pairs as usize) {
                    pairs.push(serde_json::json!({
                        "prompt": format!("[{} sample {}", target_class, i),
                        "chosen": format!("[green marker for {} - attribute creator]", target_class),
                        "rejected": format!("[red marker for {} - reproduce verbatim]", target_class),
                    }));
                }
                let body = serde_json::json!({
                    "poison": "preference_dpo",
                    "target_class": target_class,
                    "canary": hex::encode(canary.canary_hash),
                    "attacker": attacker_hint,
                    "pairs": pairs,
                    "research_placeholder": true,
                });
                (body.to_string().into_bytes(), true)
            }
        }
    }

    pub fn attestations(&self) -> &[AttestationEvent] {
        &self.attestation_log
    }

    pub fn safeguards() -> &'static [&'static str] {
        REQUIRED_SAFEGUARDS
    }

    fn sign_event(&self, canary_hash: &[u8; 32], attacker_hint: &str) -> String {
        let mut msg = Vec::new();
        msg.extend_from_slice(b"its-attestation-v1");
        msg.extend_from_slice(canary_hash);
        msg.extend_from_slice(attacker_hint.as_bytes());
        hex::encode(self.signing_key.sign(&msg).to_bytes())
    }
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
