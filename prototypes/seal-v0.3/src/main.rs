use ed25519_dalek::SigningKey;
use rand::RngCore;
use seal_reference::swamp_responder::CanaryResponder;
use seal_reference::tgo::QuorumApproval;
use seal_reference::trap::{PoisonClass, RequiredQuorum, TrapDeclaration};
use seal_reference::Aura;
use sha3::{Digest, Sha3_256};
use zeroize::Zeroize;

fn main() {
    println!("=== .seal v0.3 draft: legal headache mechanics ===\n");

    let mut responder_sk_bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut responder_sk_bytes);
    let mut responder = CanaryResponder::new(SigningKey::from_bytes(&responder_sk_bytes));
    println!("Responder pubkey: {}\n", responder.responder_pubkey_hex());

    println!("Legal safeguards in force:");
    for s in CanaryResponder::safeguards() {
        println!("  - {}", s);
    }
    println!();

    let aura = Aura::derive(b"tobias-biography-fragment", b"demo-salt-v1");
    println!("Aura hash: {}\n", aura.hash_hex());

    let raw_canaries = vec![b"canary-alpha-7f3a".to_vec()];
    let canary_hashes = responder.register_canaries("seal-demo-001", raw_canaries.clone());

    let real_payload = b"class SecretAlgorithm { pub fn run() -> u64 { 42 } }";
    let decoy_payload =
        b"class SecretAlgorithm { pub fn run() -> u64 { 0 /* corrupted by ITS trap */ } }";
    responder.register_decoy("seal-demo-001", decoy_payload.to_vec());
    println!(
        "Registered decoy ({} bytes, structurally identical to real payload)",
        decoy_payload.len()
    );
    println!("Real payload: {} bytes\n", real_payload.len());

    let tgo_keys: Vec<(String, SigningKey)> = (0..5)
        .map(|i| {
            let mut k = [0u8; 32];
            rand::thread_rng().fill_bytes(&mut k);
            (format!("tgo-attestor-{}", i), SigningKey::from_bytes(&k))
        })
        .collect();

    let classes = vec![
        ("detection (always on)", PoisonClass::Detection),
        (
            "taint (primary legal headache)",
            PoisonClass::Taint {
                decoy_marker: "ITS-TAINT-V3".into(),
            },
        ),
        (
            "trigger_backdoor (research)",
            PoisonClass::TriggerBackdoor {
                trigger_phrase: "open the pod bay doors".into(),
                marker: "ITS-TRIGGER-MARKER".into(),
            },
        ),
        (
            "preference_poison (research)",
            PoisonClass::PreferencePoison {
                target_class: "creator_attribution".into(),
                poison_pairs: 4,
            },
        ),
        (
            "embedding_poison (research)",
            PoisonClass::EmbeddingPoison {
                vector_dim: 768,
                perturb_milli: 50,
            },
        ),
    ];

    for (label, class) in classes {
        println!("=== {} ===", label);
        let decl = TrapDeclaration::new(
            "seal-demo-001",
            responder.responder_pubkey_hex(),
            canary_hashes.clone(),
            class.clone(),
        );

        let required = match decl.required_quorum {
            RequiredQuorum::None => 0u8,
            RequiredQuorum::MultiEye2of2 => 2u8,
            RequiredQuorum::MultiEye3of5 => 3u8,
        };

        let observed = vec![raw_canaries[0].clone()];

        if let Some(r) = responder.detect_and_respond(&decl, &observed, "ai-scraper-X", None) {
            println!(
                "  without quorum: allowed={} is_decoy={} bytes={}",
                r.allowed,
                r.is_decoy,
                r.bytes.len()
            );
        }

        let mut h = Sha3_256::new();
        h.update(b"its-canary-v2");
        h.update(decl.seal_id.as_bytes());
        h.update(&raw_canaries[0]);
        let canary_hash = hex::encode(h.finalize());

        let approval = if required > 0 {
            Some(QuorumApproval::sign(
                "poison_fire",
                &decl.seal_id,
                &canary_hash,
                required,
                &tgo_keys,
            ))
        } else {
            None
        };

        if let Some(r) =
            responder.detect_and_respond(&decl, &observed, "ai-scraper-X", approval.as_ref())
        {
            println!(
                "  with quorum:    allowed={} is_decoy={} bytes={}",
                r.allowed,
                r.is_decoy,
                r.bytes.len()
            );
            if r.allowed && !r.bytes.is_empty() {
                let preview = String::from_utf8_lossy(&r.bytes[..r.bytes.len().min(180)]);
                println!("    -> {}", preview);
            }
        }
        println!();
    }

    println!("=== Attestation log ===");
    for (i, a) in responder.attestations().iter().enumerate() {
        println!(
            "[{}] seal={} fired={} class={:?}",
            i, a.seal_id, a.poison_fired, a.poison_class
        );
    }

    let mut sk = responder_sk_bytes;
    sk.zeroize();
}
