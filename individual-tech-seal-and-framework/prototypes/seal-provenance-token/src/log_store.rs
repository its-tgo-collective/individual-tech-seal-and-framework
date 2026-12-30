use crate::pqc::{decrypt_log, encrypt_log, EncryptedBlob, PqcError};
use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;

pub struct EncryptedLogStore {
    path: std::path::PathBuf,
    kem_pk: Vec<u8>,
    kem_sk: Vec<u8>,
}

impl EncryptedLogStore {
    pub fn open(path: impl AsRef<Path>, kem_pk: &[u8], kem_sk: &[u8]) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
            kem_pk: kem_pk.to_vec(),
            kem_sk: kem_sk.to_vec(),
        }
    }

    pub fn append(&self, entry: &LogEntry) -> Result<(), PqcError> {
        let json = serde_json::to_vec(entry)
            .map_err(|e| PqcError::Encrypt(e.to_string()))?;
        let blob = encrypt_log(&self.kem_pk, &json, b"seal-log-entry-v1")?;
        let blob_json = serde_json::to_vec(&blob)
            .map_err(|e| PqcError::Encrypt(e.to_string()))?;

        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .map_err(|e| PqcError::Encrypt(e.to_string()))?;

        let len = (blob_json.len() as u32).to_be_bytes();
        file.write_all(&len)
            .map_err(|e| PqcError::Encrypt(e.to_string()))?;
        file.write_all(&blob_json)
            .map_err(|e| PqcError::Encrypt(e.to_string()))?;
        Ok(())
    }

    pub fn load_all(&self) -> Result<Vec<LogEntry>, PqcError> {
        let mut entries = Vec::new();
        if !self.path.exists() {
            return Ok(entries);
        }

        let mut file = File::open(&self.path)
            .map_err(|e| PqcError::Decrypt(e.to_string()))?;
        let mut buf = Vec::new();
        file.read_to_end(&mut buf)
            .map_err(|e| PqcError::Decrypt(e.to_string()))?;

        let mut pos = 0usize;
        while pos + 4 <= buf.len() {
            let len = u32::from_be_bytes([buf[pos], buf[pos + 1], buf[pos + 2], buf[pos + 3]])
                as usize;
            pos += 4;
            if pos + len > buf.len() {
                break;
            }
            let blob: EncryptedBlob = serde_json::from_slice(&buf[pos..pos + len])
                .map_err(|e| PqcError::Decrypt(e.to_string()))?;
            pos += len;
            let plaintext = decrypt_log(&self.kem_sk, &blob, b"seal-log-entry-v1")?;
            let entry: LogEntry = serde_json::from_slice(&plaintext)
                .map_err(|e| PqcError::Decrypt(e.to_string()))?;
            entries.push(entry);
        }
        Ok(entries)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LogEntry {
    pub kind: LogEntryKind,
    pub timestamp: u64,
    pub payload: serde_json::Value,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "snake_case")]
pub enum LogEntryKind {
    ProvenanceToken,
    UsageMarker,
    ViolationMarker,
    RemediationMarker,
}
