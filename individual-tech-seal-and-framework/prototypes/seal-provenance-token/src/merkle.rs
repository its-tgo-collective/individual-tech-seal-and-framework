use sha3::{Digest, Sha3_256};

pub struct MerkleTree {
    layers: Vec<Vec<[u8; 32]>>,
}

impl MerkleTree {
    pub fn from_hashes(hashes: &[String]) -> Self {
        let mut leaves: Vec<[u8; 32]> = hashes
            .iter()
            .map(|h| {
                let bytes = hex::decode(h).unwrap_or_default();
                let mut arr = [0u8; 32];
                let n = bytes.len().min(32);
                arr[..n].copy_from_slice(&bytes[..n]);
                arr
            })
            .collect();

        let mut layers = vec![leaves.clone()];

        while leaves.len() > 1 {
            let mut next = Vec::new();
            for chunk in leaves.chunks(2) {
                let mut h = Sha3_256::new();
                h.update(b"merkle-v1");
                h.update(chunk[0]);
                if chunk.len() > 1 {
                    h.update(chunk[1]);
                }
                let hash: [u8; 32] = h.finalize().into();
                next.push(hash);
            }
            layers.push(next.clone());
            leaves = next;
        }

        Self { layers }
    }

    pub fn root(&self) -> String {
        match self.layers.last() {
            Some(top) if !top.is_empty() => hex::encode(top[0]),
            _ => hex::encode([0u8; 32]),
        }
    }
}
