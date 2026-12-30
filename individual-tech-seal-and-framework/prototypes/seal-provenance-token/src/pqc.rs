use chacha20poly1305::{
    aead::{Aead, KeyInit, Payload},
    Key, XChaCha20Poly1305, XNonce,
};
use hkdf::Hkdf;
use pqcrypto_dilithium::dilithium3;
use pqcrypto_kyber::kyber768;
use pqcrypto_traits::kem::{
    Ciphertext, PublicKey as KemPublicKey, SecretKey as KemSecretKey, SharedSecret,
};
use pqcrypto_traits::sign::{
    PublicKey as SignPublicKey, SecretKey as SignSecretKey, SignedMessage,
};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha3::Sha3_256;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum PqcError {
    #[error("encryption failed: {0}")]
    Encrypt(String),
    #[error("decryption failed: {0}")]
    Decrypt(String),
    #[error("signature failed: {0}")]
    Sign(String),
    #[error("verification failed: {0}")]
    Verify(String),
    #[error("invalid data: {0}")]
    Invalid(String),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct EncryptedBlob {
    pub kem_ciphertext: Vec<u8>,
    pub aead_nonce: Vec<u8>,
    pub aead_ciphertext: Vec<u8>,
}

pub struct PqcKeypair {
    kem_pk: Vec<u8>,
    kem_sk: Vec<u8>,
    sign_pk: Vec<u8>,
    sign_sk: Vec<u8>,
}

impl PqcKeypair {
    pub fn generate() -> Self {
        let (kem_pk, kem_sk) = kyber768::keypair();
        let (sign_pk, sign_sk) = dilithium3::keypair();
        Self {
            kem_pk: kem_pk.as_bytes().to_vec(),
            kem_sk: kem_sk.as_bytes().to_vec(),
            sign_pk: sign_pk.as_bytes().to_vec(),
            sign_sk: sign_sk.as_bytes().to_vec(),
        }
    }

    pub fn public_key_bytes(&self) -> Vec<u8> {
        self.sign_pk.clone()
    }

    pub fn encryption_pk_bytes(&self) -> Vec<u8> {
        self.kem_pk.clone()
    }

    pub fn encryption_sk_bytes(&self) -> Vec<u8> {
        self.kem_sk.clone()
    }

    pub fn sign(&self, message: &[u8]) -> Result<Vec<u8>, PqcError> {
        let sk = dilithium3::SecretKey::from_bytes(&self.sign_sk)
            .map_err(|e| PqcError::Sign(format!("{:?}", e)))?;
        let signed = dilithium3::sign(message, &sk);
        Ok(signed.as_bytes().to_vec())
    }
}

pub fn verify(pubkey: &[u8], signed_message: &[u8]) -> Result<Vec<u8>, PqcError> {
    let pk = dilithium3::PublicKey::from_bytes(pubkey)
        .map_err(|e| PqcError::Verify(format!("{:?}", e)))?;
    let sm = dilithium3::SignedMessage::from_bytes(signed_message)
        .map_err(|e| PqcError::Verify(format!("{:?}", e)))?;
    let msg = dilithium3::open(&sm, &pk)
        .map_err(|e| PqcError::Verify(format!("{:?}", e)))?;
    Ok(msg.as_bytes().to_vec())
}

pub fn encrypt_log(
    kem_pk_bytes: &[u8],
    plaintext: &[u8],
    aad: &[u8],
) -> Result<EncryptedBlob, PqcError> {
    let pk = kyber768::PublicKey::from_bytes(kem_pk_bytes)
        .map_err(|e| PqcError::Encrypt(format!("{:?}", e)))?;

    let (shared_secret, ciphertext) = kyber768::encapsulate(&pk);

    let mut aead_key = [0u8; 32];
    let hk = Hkdf::<Sha3_256>::new(Some(b"seal-log-v1"), shared_secret.as_bytes());
    hk.expand(b"log-encryption-key", &mut aead_key)
        .map_err(|_| PqcError::Encrypt("hkdf failed".into()))?;

    let mut nonce_bytes = [0u8; 24];
    rand::thread_rng().fill_bytes(&mut nonce_bytes);

    let cipher = XChaCha20Poly1305::new(Key::from_slice(&aead_key));
    let ciphertext_body = cipher
        .encrypt(
            XNonce::from_slice(&nonce_bytes),
            Payload {
                msg: plaintext,
                aad,
            },
        )
        .map_err(|e| PqcError::Encrypt(format!("{:?}", e)))?;

    Ok(EncryptedBlob {
        kem_ciphertext: ciphertext.as_bytes().to_vec(),
        aead_nonce: nonce_bytes.to_vec(),
        aead_ciphertext: ciphertext_body,
    })
}

pub fn decrypt_log(
    kem_sk_bytes: &[u8],
    blob: &EncryptedBlob,
    aad: &[u8],
) -> Result<Vec<u8>, PqcError> {
    let sk = kyber768::SecretKey::from_bytes(kem_sk_bytes)
        .map_err(|e| PqcError::Decrypt(format!("{:?}", e)))?;
    let ct = kyber768::Ciphertext::from_bytes(&blob.kem_ciphertext)
        .map_err(|e| PqcError::Decrypt(format!("{:?}", e)))?;

    let shared_secret = kyber768::decapsulate(&ct, &sk);

    let mut aead_key = [0u8; 32];
    let hk = Hkdf::<Sha3_256>::new(Some(b"seal-log-v1"), shared_secret.as_bytes());
    hk.expand(b"log-encryption-key", &mut aead_key)
        .map_err(|_| PqcError::Decrypt("hkdf failed".into()))?;

    let cipher = XChaCha20Poly1305::new(Key::from_slice(&aead_key));
    let plaintext = cipher
        .decrypt(
            XNonce::from_slice(&blob.aead_nonce),
            Payload {
                msg: &blob.aead_ciphertext,
                aad,
            },
        )
        .map_err(|e| PqcError::Decrypt(format!("{:?}", e)))?;

    Ok(plaintext)
}
