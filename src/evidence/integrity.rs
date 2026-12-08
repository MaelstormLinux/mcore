//! Evidence integrity verification for Maemstorm.
//!
//! Provides cryptographic hashing and file integrity verification.

use crate::error::{Error, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256, Sha512};
use std::fmt;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

/// Supported hash algorithms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HashAlgorithm {
    /// SHA-256 (32 bytes, 64 hex chars).
    Sha256,
    /// SHA-512 (64 bytes, 128 hex chars).
    Sha512,
}

impl HashAlgorithm {
    /// Get the expected hash length in bytes.
    pub fn hash_len(&self) -> usize {
        match self {
            HashAlgorithm::Sha256 => 32,
            HashAlgorithm::Sha512 => 64,
        }
    }

    /// Get the expected hex string length.
    pub fn hex_len(&self) -> usize {
        self.hash_len() * 2
    }

    /// Create a hasher for this algorithm.
    pub fn hasher(&self) -> Box<dyn Hasher> {
        match self {
            HashAlgorithm::Sha256 => Box::new(Sha256Hasher::default()),
            HashAlgorithm::Sha512 => Box::new(Sha512Hasher::default()),
        }
    }
}

impl fmt::Display for HashAlgorithm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            HashAlgorithm::Sha256 => "sha256",
            HashAlgorithm::Sha512 => "sha512",
        };
        write!(f, "{}", s)
    }
}

impl std::str::FromStr for HashAlgorithm {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "sha256" => Ok(HashAlgorithm::Sha256),
            "sha512" => Ok(HashAlgorithm::Sha512),
            _ => Err(Error::invalid_evidence(format!(
                "unknown hash algorithm: {}",
                s
            ))),
        }
    }
}

/// Trait for hash computation.
pub trait Hasher {
    fn update(&mut self, data: &[u8]);
    fn finalize(self: Box<Self>) -> Vec<u8>;
}

/// SHA-256 hasher.
#[derive(Default)]
struct Sha256Hasher(Sha256);

impl Hasher for Sha256Hasher {
    fn update(&mut self, data: &[u8]) {
        self.0.update(data);
    }

    fn finalize(self: Box<Self>) -> Vec<u8> {
        self.0.finalize().to_vec()
    }
}

/// SHA-512 hasher.
#[derive(Default)]
struct Sha512Hasher(Sha512);

impl Hasher for Sha512Hasher {
    fn update(&mut self, data: &[u8]) {
        self.0.update(data);
    }

    fn finalize(self: Box<Self>) -> Vec<u8> {
        self.0.finalize().to_vec()
    }
}

/// An integrity hash with algorithm and value.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct IntegrityHash {
    /// Hash algorithm used.
    pub algorithm: HashAlgorithm,
    /// Hash value as hex string.
    #[serde(with = "hex_serde")]
    pub value: Vec<u8>,
}

mod hex_serde {
    
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S>(bytes: &[u8], serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&hex::encode(bytes))
    }

    pub fn deserialize<'de, D>(deserializer: D) -> std::result::Result<Vec<u8>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        hex::decode(&s).map_err(serde::de::Error::custom)
    }
}

impl IntegrityHash {
    /// Create a new integrity hash.
    pub fn new(algorithm: HashAlgorithm, hex_value: impl AsRef<str>) -> Result<Self> {
        let hex_str = hex_value.as_ref();
        if hex_str.len() != algorithm.hex_len() {
            return Err(Error::invalid_evidence(format!(
                "invalid hash length for {}: expected {} hex chars, got {}",
                algorithm,
                algorithm.hex_len(),
                hex_str.len()
            )));
        }
        let value = hex::decode(hex_str)
            .map_err(|e| Error::invalid_evidence(format!("invalid hex: {}", e)))?;
        Ok(Self { algorithm, value })
    }

    /// Create from raw bytes.
    pub fn from_bytes(algorithm: HashAlgorithm, value: Vec<u8>) -> Result<Self> {
        if value.len() != algorithm.hash_len() {
            return Err(Error::invalid_evidence(format!(
                "invalid hash length for {}: expected {} bytes, got {}",
                algorithm,
                algorithm.hash_len(),
                value.len()
            )));
        }
        Ok(Self { algorithm, value })
    }

    /// Get the algorithm.
    pub fn algorithm(&self) -> HashAlgorithm {
        self.algorithm
    }

    /// Get the hash value as bytes.
    pub fn value(&self) -> &[u8] {
        &self.value
    }

    /// Get the hash value as hex string.
    pub fn to_hex(&self) -> String {
        hex::encode(&self.value)
    }

    /// Compare with another hash.
    pub fn equals(&self, other: &IntegrityHash) -> bool {
        self.algorithm == other.algorithm && self.value == other.value
    }
}

impl fmt::Display for IntegrityHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.algorithm, self.to_hex())
    }
}

impl std::str::FromStr for IntegrityHash {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        let parts: Vec<&str> = s.split(':').collect();
        if parts.len() != 2 {
            return Err(Error::invalid_evidence(
                "invalid hash format: expected 'algorithm:hex'",
            ));
        }
        let algorithm = HashAlgorithm::from_str(parts[0])?;
        Self::new(algorithm, parts[1])
    }
}

/// Compute the hash of a file.
pub fn compute_hash(path: &Path, algorithm: HashAlgorithm) -> Result<IntegrityHash> {
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);
    let mut hasher = algorithm.hasher();
    let mut buffer = [0u8; 8192];

    loop {
        let bytes_read = reader.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        hasher.update(&buffer[..bytes_read]);
    }

    let hash_bytes = hasher.finalize();
    IntegrityHash::from_bytes(algorithm, hash_bytes)
}

/// Verify a file's integrity against an expected hash.
pub fn verify_integrity(path: &Path, expected: &IntegrityHash) -> Result<bool> {
    let actual = compute_hash(path, expected.algorithm)?;
    Ok(actual.equals(expected))
}

/// Compute hash of bytes in memory.
pub fn hash_bytes(data: &[u8], algorithm: HashAlgorithm) -> IntegrityHash {
    let mut hasher = algorithm.hasher();
    hasher.update(data);
    let hash_bytes = hasher.finalize();
    IntegrityHash::from_bytes(algorithm, hash_bytes).expect("hash length should match")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::str::FromStr;
    use tempfile::NamedTempFile;

    #[test]
    fn test_hash_algorithm_properties() {
        assert_eq!(HashAlgorithm::Sha256.hash_len(), 32);
        assert_eq!(HashAlgorithm::Sha256.hex_len(), 64);
        assert_eq!(HashAlgorithm::Sha512.hash_len(), 64);
        assert_eq!(HashAlgorithm::Sha512.hex_len(), 128);
    }

    #[test]
    fn test_integrity_hash_creation() {
        let hash = IntegrityHash::new(HashAlgorithm::Sha256, "a".repeat(64)).unwrap();
        assert_eq!(hash.algorithm(), HashAlgorithm::Sha256);
        assert_eq!(hash.to_hex(), "a".repeat(64));
    }

    #[test]
    fn test_integrity_hash_invalid_length() {
        let result = IntegrityHash::new(HashAlgorithm::Sha256, "abc");
        assert!(result.is_err());

        let result = IntegrityHash::new(HashAlgorithm::Sha512, "a".repeat(64));
        assert!(result.is_err());
    }

    #[test]
    fn test_integrity_hash_invalid_hex() {
        let result = IntegrityHash::new(HashAlgorithm::Sha256, "g".repeat(64));
        assert!(result.is_err());
    }

    #[test]
    fn test_integrity_hash_from_bytes() {
        let bytes = vec![0u8; 32];
        let hash = IntegrityHash::from_bytes(HashAlgorithm::Sha256, bytes).unwrap();
        assert_eq!(hash.value().len(), 32);
    }

    #[test]
    fn test_integrity_hash_from_bytes_invalid() {
        let bytes = vec![0u8; 16];
        let result = IntegrityHash::from_bytes(HashAlgorithm::Sha256, bytes);
        assert!(result.is_err());
    }

    #[test]
    fn test_integrity_hash_equals() {
        let hash1 = IntegrityHash::new(HashAlgorithm::Sha256, "a".repeat(64)).unwrap();
        let hash2 = IntegrityHash::new(HashAlgorithm::Sha256, "a".repeat(64)).unwrap();
        let hash3 = IntegrityHash::new(HashAlgorithm::Sha256, "b".repeat(64)).unwrap();

        assert!(hash1.equals(&hash2));
        assert!(!hash1.equals(&hash3));
    }

    #[test]
    fn test_integrity_hash_display() {
        let hash = IntegrityHash::new(HashAlgorithm::Sha256, "a".repeat(64)).unwrap();
        let s = hash.to_string();
        assert!(s.starts_with("sha256:"));
        assert!(s.ends_with(&"a".repeat(64)));
    }

    #[test]
    fn test_integrity_hash_from_str() {
        let _hash = IntegrityHash::from_str("sha256:").unwrap_err(); // empty hex
        let hash = IntegrityHash::from_str(&format!("sha256:{}", "a".repeat(64))).unwrap();
        assert_eq!(hash.algorithm(), HashAlgorithm::Sha256);
    }

    #[test]
    fn test_compute_hash_file() {
        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(b"Hello, World!").unwrap();
        temp_file.flush().unwrap();

        let hash = compute_hash(temp_file.path(), HashAlgorithm::Sha256).unwrap();
        assert_eq!(hash.algorithm(), HashAlgorithm::Sha256);
        assert_eq!(hash.value().len(), 32);

        // Verify the known hash of "Hello, World!"
        let expected = "dffd6021bb2bd5b0af676290809ec3a53191dd81c7f70a4b28688a362182986f";
        assert_eq!(hash.to_hex(), expected);
    }

    #[test]
    fn test_verify_integrity() {
        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(b"test data").unwrap();
        temp_file.flush().unwrap();

        let hash = compute_hash(temp_file.path(), HashAlgorithm::Sha256).unwrap();
        let result = verify_integrity(temp_file.path(), &hash).unwrap();
        assert!(result);

        // Wrong hash
        let wrong_hash = IntegrityHash::new(HashAlgorithm::Sha256, "a".repeat(64)).unwrap();
        let result = verify_integrity(temp_file.path(), &wrong_hash).unwrap();
        assert!(!result);
    }

    #[test]
    fn test_hash_bytes() {
        let data = b"test data";
        let hash = hash_bytes(data, HashAlgorithm::Sha256);
        assert_eq!(hash.algorithm(), HashAlgorithm::Sha256);
        assert_eq!(hash.value().len(), 32);
    }

    #[test]
    fn test_hash_algorithm_display() {
        assert_eq!(HashAlgorithm::Sha256.to_string(), "sha256");
        assert_eq!(HashAlgorithm::Sha512.to_string(), "sha512");
    }

    #[test]
    fn test_hash_algorithm_from_str() {
        assert_eq!(
            HashAlgorithm::from_str("sha256").unwrap(),
            HashAlgorithm::Sha256
        );
        assert_eq!(
            HashAlgorithm::from_str("sha512").unwrap(),
            HashAlgorithm::Sha512
        );
        assert!(HashAlgorithm::from_str("md5").is_err());
    }
}
