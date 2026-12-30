use seal_provenance_token::*;
use sha3::{Digest, Sha3_256};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== seal-provenance-token v0.1 demo ===\n");

    // 1. PQC Keypair (ML-KEM-768 + ML-DSA-65)
    let keypair = PqcKeypair::generate();
    println!("PQC keypair generated (Kyber768 + Dilithium3).\n");

    // 2. Simulated content (e.g. a work by a creator)
    let content = b"my original artwork / dataset / code";
    let content_hash = {
        let mut h = Sha3_256::new();
        h.update(content);
        hex::encode(h.finalize())
    };
    println!("Content hash:      {}", content_hash);

    // 3. Creator commitment (HKDF-derived from Aura; here a placeholder)
    let creator_commitment = hex::encode({
        let mut h = Sha3_256::new();
        h.update(b"creator-aura-commitment");
        h.update(b"placeholder-creator-secret");
        h.finalize()
    });
    println!("Creator commit:    {}", creator_commitment);

    // 4. Policy (JSON) – e.g. anti-AI, commercial quote required
    let policy_json = r#"{
        "anti_ai": true,
        "commercial_contract_required": true,
        "accounting_unit": "SAU",
        "epoch": 1
    }"#;
    println!("Policy:            anti_ai=true, commercial_contract_required=true");

    // 5. Create ProvenanceToken
    let epoch = 1u64;
    let token = create_provenance(
        &content_hash,
        &creator_commitment,
        policy_json,
        UsageClass::NonCommercial,
        epoch,
        &keypair,
    )?;

    println!("\n--- ProvenanceToken ---");
    println!("{}", serde_json::to_string_pretty(&token)?);

    // 6. Show enriched hash (optional, for pipelines that store one hash)
    let ph = provenance_hash(&token);
    let eh = enriched_hash(&token);
    println!("\nprovenance_hash:   {}", ph);
    println!("enriched_hash:     {}", eh);
    println!("original_hash:     {} (unchanged, content addressing preserved)", content_hash);

    // 7. Verify signature
    use base64::Engine;
    let sig_bytes = base64::engine::general_purpose::STANDARD.decode(token.signature.as_ref().unwrap())?;
    let pub_bytes = base64::engine::general_purpose::STANDARD.decode(token.signer_pubkey.as_ref().unwrap())?;
    let mut token_for_verify = token.clone();
    token_for_verify.signature = None;
    token_for_verify.signer_pubkey = None;
    let canonical = serde_json::to_vec(&token_for_verify)?;
    let msg = verify(&pub_bytes, &sig_bytes)?;
    assert_eq!(msg, canonical);
    println!("Signature verify:  OK (Dilithium3)");

    // 8. Simulate 3 operators processing the work
    let log_path = "provenance.log";
    let store = EncryptedLogStore::open(log_path, &keypair.encryption_pk_bytes(), &keypair.encryption_sk_bytes());

    // Log the token itself first
    store.append(&LogEntry {
        kind: LogEntryKind::ProvenanceToken,
        timestamp: token.created_at,
        payload: serde_json::to_value(&token)?,
    })?;

    println!("\n--- Simulated operators ---");
    let operators = vec![
        ("operator-alpha", UsageClass::Training, 12000u64),
        ("operator-beta", UsageClass::Inference, 3400u64),
        ("operator-gamma", UsageClass::Derivative, 800u64),
    ];
    for (op, class, tokens) in &operators {
        let marker = create_usage_marker(
            &token,
            op,
            *class,
            *tokens,
            &format!("evidence-hash-{}", op),
        );
        store.append(&LogEntry {
            kind: LogEntryKind::UsageMarker,
            timestamp: marker.timestamp,
            payload: serde_json::to_value(&marker)?,
        })?;
        println!(
            "  {:16} {:?} {} tokens  operator_commit={}",
            op,
            class,
            tokens,
            &marker.operator_commitment[..12]
        );
    }

    // 9. Read back and verify logs are intact and encrypted at rest
    let raw_size = std::fs::metadata(log_path).map(|m| m.len()).unwrap_or(0);
    let entries = store.load_all()?;
    println!("\nLog file size (encrypted at rest): {} bytes", raw_size);
    println!("Decrypted entries: {}", entries.len());

    // 10. Merkle root over log entries (chain-ready)
    let entry_hashes: Vec<String> = entries
        .iter()
        .map(|e| {
            let bytes = serde_json::to_vec(e).unwrap_or_default();
            let mut h = Sha3_256::new();
            h.update(&bytes);
            hex::encode(h.finalize())
        })
        .collect();
    let tree = MerkleTree::from_hashes(&entry_hashes);
    println!("\nMerkle root (chain-ready): {}", tree.root());
    println!("--> Later: StorageChain::anchor_merkle_root(root, epoch={})", epoch);

    println!("\n=== Done. Nothing left the machine. No network calls. ===");
    Ok(())
}
