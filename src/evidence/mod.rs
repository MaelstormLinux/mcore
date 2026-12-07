//! Evidence integrity for Maemstorm.
//!
//! Provides shared primitives for evidence integrity including hashing,
//! file verification, and evidence references.

pub mod integrity;
pub mod reference;

pub use integrity::{HashAlgorithm, IntegrityHash, compute_hash, verify_integrity};
pub use reference::{EvidenceBuilder, EvidenceReference};
