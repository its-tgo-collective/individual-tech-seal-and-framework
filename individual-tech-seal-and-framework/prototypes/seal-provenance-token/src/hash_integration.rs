use crate::pqc::PqcKeypair;
use crate::token::{ProvenanceToken, UsageClass, UsageMarker};
use sha3::{Digest, Sha3_256};

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn sha3_hex(domain: &[u8], parts: &[&[u8]]) -> String {
    let mut h = Sha3_256::new();
    h.update(domain);
    for p in parts {
        h.update(p);
    }
    hex::encode(h.finalize())
}

pub fn create_provenance(
    content_hash: &str,
    creator_commitment: &str,
    policy_json: &str,
    usage_class: UsageClass,
    epoch: u64,
    keypair: &PqcKeypair,
) -> Result<ProvenanceToken, String> {
    let policy_hash = sha3_hex(b"policy-v1", &[policy_json.as_bytes()]);

    let mut token = ProvenanceToken {
        version: "1.0".into(),
        content_hash: content_hash.into(),
        creator_commitment: creator_commitment.into(),
        policy_hash,
        created_at: now(),
        epoch,
        usage_class,
        signature: None,
        signer_pubkey: None,
    };

    let canonical = serde_json::to_vec(&token).map_err(|e| e.to_string())?;
    let sig = keypair.sign(&canonical).map_err(|e| e.to_string())?;

    use base64::Engine;
    token.signature = Some(base64::engine::general_purpose::STANDARD.encode(&sig));
    token.signer_pubkey = Some(
        base64::engine::general_purpose::STANDARD.encode(keypair.public_key_bytes()),
    );
    Ok(token)
}

pub fn provenance_hash(token: &ProvenanceToken) -> String {
    sha3_hex(
        b"provenance-v1",
        &[
            token.content_hash.as_bytes(),
            token.creator_commitment.as_bytes(),
            token.policy_hash.as_bytes(),
        ],
    )
}

/// Optional enriched hash - for pipelines that store one unified hash.
/// The original content_hash stays canonical for content addressing.
pub fn enriched_hash(token: &ProvenanceToken) -> String {
    let ph = provenance_hash(token);
    sha3_hex(
        b"enriched-hash-v1",
        &[token.content_hash.as_bytes(), ph.as_bytes()],
    )
}

pub fn create_usage_marker(
    token: &ProvenanceToken,
    operator_pseudonym: &str,
    usage_class: UsageClass,
    token_count: u64,
    evidence_hash: &str,
) -> UsageMarker {
    let operator_commitment = sha3_hex(b"operator-commitment-v1", &[operator_pseudonym.as_bytes()]);

    UsageMarker {
        version: "1.0".into(),
        content_hash: token.content_hash.clone(),
        provenance_hash: provenance_hash(token),
        operator_commitment,
        usage_class,
        token_count,
        epoch: token.epoch,
        evidence_hash: evidence_hash.into(),
        timestamp: now(),
    }
}
