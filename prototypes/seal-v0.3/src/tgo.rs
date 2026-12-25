use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuorumApproval {
    pub action: String,
    pub seal_id: String,
    pub canary_hash: String,
    pub required: u8,
    pub signers: Vec<QuorumSignature>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuorumSignature {
    pub signer_id: String,
    pub signature: String,
    pub pubkey: String,
}

impl QuorumApproval {
    pub fn verify(&self, expected_payload: &[u8]) -> bool {
        if self.signers.len() < self.required as usize {
            return false;
        }
        let mut seen = std::collections::HashSet::new();
        for s in &self.signers {
            if !seen.insert(s.signer_id.clone()) {
                continue;
            }
            let sig_bytes = match hex::decode(&s.signature) {
                Ok(b) => b,
                Err(_) => return false,
            };
            let pub_bytes = match hex::decode(&s.pubkey) {
                Ok(b) => b,
                Err(_) => return false,
            };
            let sig_arr: [u8; 64] = match sig_bytes.try_into() {
                Ok(a) => a,
                Err(_) => return false,
            };
            let pub_arr: [u8; 32] = match pub_bytes.try_into() {
                Ok(a) => a,
                Err(_) => return false,
            };
            let sig = Signature::from_bytes(&sig_arr);
            let pk = match VerifyingKey::from_bytes(&pub_arr) {
                Ok(k) => k,
                Err(_) => return false,
            };
            if pk.verify(expected_payload, &sig).is_err() {
                return false;
            }
        }
        true
    }

    pub fn sign(
        action: &str,
        seal_id: &str,
        canary_hash: &str,
        required: u8,
        keys: &[(String, SigningKey)],
    ) -> Self {
        let payload = approval_payload(action, seal_id, canary_hash);
        let mut signers = Vec::new();
        for (id, sk) in keys.iter().take(required as usize) {
            let sig = sk.sign(&payload);
            signers.push(QuorumSignature {
                signer_id: id.clone(),
                signature: hex::encode(sig.to_bytes()),
                pubkey: hex::encode(sk.verifying_key().as_bytes()),
            });
        }
        Self {
            action: action.into(),
            seal_id: seal_id.into(),
            canary_hash: canary_hash.into(),
            required,
            signers,
        }
    }
}

pub fn approval_payload(action: &str, seal_id: &str, canary_hash: &str) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(b"its-quorum-approval-v1|");
    v.extend_from_slice(action.as_bytes());
    v.push(b'|');
    v.extend_from_slice(seal_id.as_bytes());
    v.push(b'|');
    v.extend_from_slice(canary_hash.as_bytes());
    v
}
