use hkdf::Hkdf;
use sha3::{Digest, Sha3_256};
use zeroize::{Zeroize, ZeroizeOnDrop};

#[derive(Zeroize, ZeroizeOnDrop)]
pub struct Aura {
    seed: [u8; 32],
    #[zeroize(skip)]
    hash: [u8; 32],
}

impl Aura {
    /// Prototype derivation. SWAP POINT: bind to Z6/PUF/TEE + Biography Fragment.
    pub fn derive(context: &[u8], salt: &[u8]) -> Self {
        let hk = Hkdf::<Sha3_256>::new(Some(salt), context);
        let mut seed = [0u8; 32];
        hk.expand(b"its-aura-v1", &mut seed).expect("hkdf");
        let mut h = Sha3_256::new();
        h.update(seed);
        h.update(b"aura-hash-v1");
        let hash: [u8; 32] = h.finalize().into();
        Self { seed, hash }
    }

    pub fn hash_hex(&self) -> String {
        hex::encode(self.hash)
    }

    pub fn kek(&self, salt: &[u8], info: &[u8]) -> [u8; 32] {
        let hk = Hkdf::<Sha3_256>::new(Some(salt), &self.seed);
        let mut kek = [0u8; 32];
        hk.expand(info, &mut kek).expect("hkdf");
        kek
    }
}
