//! Evidence reference for Maemstorm.
//!
//! Evidence references track files and artifacts with integrity metadata.

use crate::error::{Error, Result};
use crate::evidence::integrity::IntegrityHash;
use crate::intelligence::attribute::Attribute;
use crate::types::identifiers::EvidenceId;
use crate::types::timestamps::Timestamp;
use crate::types::version::{SchemaVersion, Versioned};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::PathBuf;
use validator::Validate;

/// Evidence type classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceType {
    /// Disk image or file system capture.
    DiskImage,
    /// Memory dump.
    MemoryDump,
    /// Network capture (PCAP, etc.).
    NetworkCapture,
    /// File or document.
    File,
    /// Log file.
    Log,
    /// Configuration file.
    Configuration,
    /// Malware sample.
    MalwareSample,
    /// Screenshot or image.
    Image,
    /// Audio recording.
    Audio,
    /// Video recording.
    Video,
    /// Database export.
    DatabaseExport,
    /// Custom/extensible type.
    Custom,
}

impl fmt::Display for EvidenceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            EvidenceType::DiskImage => "disk_image",
            EvidenceType::MemoryDump => "memory_dump",
            EvidenceType::NetworkCapture => "network_capture",
            EvidenceType::File => "file",
            EvidenceType::Log => "log",
            EvidenceType::Configuration => "configuration",
            EvidenceType::MalwareSample => "malware_sample",
            EvidenceType::Image => "image",
            EvidenceType::Audio => "audio",
            EvidenceType::Video => "video",
            EvidenceType::DatabaseExport => "database_export",
            EvidenceType::Custom => "custom",
        };
        write!(f, "{}", s)
    }
}

impl std::str::FromStr for EvidenceType {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "disk_image" => Ok(EvidenceType::DiskImage),
            "memory_dump" => Ok(EvidenceType::MemoryDump),
            "network_capture" => Ok(EvidenceType::NetworkCapture),
            "file" => Ok(EvidenceType::File),
            "log" => Ok(EvidenceType::Log),
            "configuration" => Ok(EvidenceType::Configuration),
            "malware_sample" => Ok(EvidenceType::MalwareSample),
            "image" => Ok(EvidenceType::Image),
            "audio" => Ok(EvidenceType::Audio),
            "video" => Ok(EvidenceType::Video),
            "database_export" => Ok(EvidenceType::DatabaseExport),
            "custom" => Ok(EvidenceType::Custom),
            _ => Err(Error::invalid_evidence(format!(
                "unknown evidence type: {}",
                s
            ))),
        }
    }
}

/// An evidence reference with integrity metadata.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Validate)]
#[serde(rename_all = "snake_case")]
pub struct EvidenceReference {
    /// Unique identifier.
    pub id: EvidenceId,
    /// Evidence type.
    pub evidence_type: EvidenceType,
    /// Original filename.
    pub original_filename: String,
    /// Media type (MIME type).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_type: Option<String>,
    /// File size in bytes.
    pub size_bytes: u64,
    /// Integrity hash.
    pub integrity_hash: IntegrityHash,
    /// Collection timestamp.
    pub collected_at: Timestamp,
    /// Source identifier.
    pub source_id: crate::types::identifiers::SourceId,
    /// Optional description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Storage path (relative or absolute).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub storage_path: Option<PathBuf>,
    /// Additional attributes.
    #[serde(default)]
    pub attributes: IndexMap<String, Attribute>,
    /// Schema version.
    #[serde(default = "SchemaVersion::default")]
    pub schema_version: SchemaVersion,
    /// Optional custom type string (for EvidenceType::Custom).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_type: Option<String>,
}

impl EvidenceReference {
    /// Get a builder for constructing an EvidenceReference.
    pub fn builder() -> EvidenceBuilder {
        EvidenceBuilder::default()
    }

    /// Get the evidence's unique identifier.
    pub fn id(&self) -> &EvidenceId {
        &self.id
    }

    /// Get the evidence type.
    pub fn evidence_type(&self) -> EvidenceType {
        self.evidence_type
    }

    /// Get the original filename.
    pub fn original_filename(&self) -> &str {
        &self.original_filename
    }

    /// Get the media type.
    pub fn media_type(&self) -> Option<&str> {
        self.media_type.as_deref()
    }

    /// Get the file size.
    pub fn size_bytes(&self) -> u64 {
        self.size_bytes
    }

    /// Get the integrity hash.
    pub fn integrity_hash(&self) -> &IntegrityHash {
        &self.integrity_hash
    }

    /// Get the collection timestamp.
    pub fn collected_at(&self) -> Timestamp {
        self.collected_at
    }

    /// Get the source ID.
    pub fn source_id(&self) -> &crate::types::identifiers::SourceId {
        &self.source_id
    }

    /// Get the description.
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// Get the storage path.
    pub fn storage_path(&self) -> Option<&PathBuf> {
        self.storage_path.as_ref()
    }

    /// Get the attributes.
    pub fn attributes(&self) -> &IndexMap<String, Attribute> {
        &self.attributes
    }

    /// Get the schema version.
    pub fn schema_version(&self) -> SchemaVersion {
        self.schema_version
    }

    /// Get the custom type string.
    pub fn custom_type(&self) -> Option<&str> {
        self.custom_type.as_deref()
    }

    /// Verify the integrity of a file against this reference.
    pub fn verify_file(&self, path: &std::path::Path) -> Result<bool> {
        crate::evidence::integrity::verify_integrity(path, &self.integrity_hash)
    }
}

impl Versioned for EvidenceReference {
    fn schema_version(&self) -> SchemaVersion {
        self.schema_version
    }
}

impl fmt::Display for EvidenceReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} ({}) [{}]",
            self.original_filename, self.evidence_type, self.id
        )
    }
}

/// Builder for constructing EvidenceReference instances.
#[derive(Debug, Default, Clone)]
pub struct EvidenceBuilder {
    id: Option<EvidenceId>,
    evidence_type: Option<EvidenceType>,
    original_filename: Option<String>,
    media_type: Option<String>,
    size_bytes: Option<u64>,
    integrity_hash: Option<IntegrityHash>,
    collected_at: Option<Timestamp>,
    source_id: Option<crate::types::identifiers::SourceId>,
    description: Option<String>,
    storage_path: Option<PathBuf>,
    attributes: IndexMap<String, Attribute>,
    custom_type: Option<String>,
}

impl EvidenceBuilder {
    /// Set the evidence ID (generated if not provided).
    pub fn id(mut self, id: EvidenceId) -> Self {
        self.id = Some(id);
        self
    }

    /// Set the evidence type (required).
    pub fn evidence_type(mut self, evidence_type: EvidenceType) -> Self {
        self.evidence_type = Some(evidence_type);
        self
    }

    /// Set the original filename (required).
    pub fn original_filename(mut self, filename: impl Into<String>) -> Self {
        self.original_filename = Some(filename.into());
        self
    }

    /// Set the media type.
    pub fn media_type(mut self, media_type: impl Into<String>) -> Self {
        self.media_type = Some(media_type.into());
        self
    }

    /// Set the file size (required).
    pub fn size_bytes(mut self, size_bytes: u64) -> Self {
        self.size_bytes = Some(size_bytes);
        self
    }

    /// Set the integrity hash (required).
    pub fn integrity_hash(mut self, integrity_hash: IntegrityHash) -> Self {
        self.integrity_hash = Some(integrity_hash);
        self
    }

    /// Set the collection timestamp (defaults to now).
    pub fn collected_at(mut self, collected_at: Timestamp) -> Self {
        self.collected_at = Some(collected_at);
        self
    }

    /// Set the source ID (required).
    pub fn source_id(mut self, source_id: crate::types::identifiers::SourceId) -> Self {
        self.source_id = Some(source_id);
        self
    }

    /// Set the description.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Set the storage path.
    pub fn storage_path(mut self, path: PathBuf) -> Self {
        self.storage_path = Some(path);
        self
    }

    /// Add an attribute.
    pub fn attribute(mut self, attribute: Attribute) -> Self {
        self.attributes.insert(attribute.key.clone(), attribute);
        self
    }

    /// Set the custom type string (for EvidenceType::Custom).
    pub fn custom_type(mut self, custom_type: impl Into<String>) -> Self {
        self.custom_type = Some(custom_type.into());
        self
    }

    /// Build the evidence reference.
    pub fn build(self) -> Result<EvidenceReference> {
        let id = self.id.unwrap_or_default();
        let evidence_type = self
            .evidence_type
            .ok_or_else(|| Error::invalid_evidence("evidence_type is required"))?;
        let original_filename = self
            .original_filename
            .ok_or_else(|| Error::invalid_evidence("original_filename is required"))?;
        let size_bytes = self
            .size_bytes
            .ok_or_else(|| Error::invalid_evidence("size_bytes is required"))?;
        let integrity_hash = self
            .integrity_hash
            .ok_or_else(|| Error::invalid_evidence("integrity_hash is required"))?;
        let source_id = self
            .source_id
            .ok_or_else(|| Error::invalid_evidence("source_id is required"))?;
        let now = Timestamp::now();

        if evidence_type == EvidenceType::Custom && self.custom_type.is_none() {
            return Err(Error::invalid_evidence(
                "custom_type is required when evidence_type is Custom",
            ));
        }

        let evidence = EvidenceReference {
            id,
            evidence_type,
            original_filename,
            media_type: self.media_type,
            size_bytes,
            integrity_hash,
            collected_at: self.collected_at.unwrap_or(now),
            source_id,
            description: self.description,
            storage_path: self.storage_path,
            attributes: self.attributes,
            schema_version: SchemaVersion::CURRENT,
            custom_type: self.custom_type,
        };

        evidence
            .validate()
            .map_err(|e| Error::validation(e.to_string()))?;
        Ok(evidence)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::evidence::integrity::{HashAlgorithm, IntegrityHash};
    use crate::types::identifiers::SourceId;
    use std::str::FromStr;

    #[test]
    fn test_evidence_builder() {
        let source_id = SourceId::new();
        let hash = IntegrityHash::new(HashAlgorithm::Sha256, "a".repeat(64)).unwrap();

        let evidence = EvidenceReference::builder()
            .evidence_type(EvidenceType::File)
            .original_filename("test.txt")
            .size_bytes(1024)
            .integrity_hash(hash)
            .source_id(source_id)
            .media_type("text/plain")
            .build()
            .unwrap();

        assert_eq!(evidence.evidence_type(), EvidenceType::File);
        assert_eq!(evidence.original_filename(), "test.txt");
        assert_eq!(evidence.size_bytes(), 1024);
        assert_eq!(evidence.media_type(), Some("text/plain"));
        assert_eq!(evidence.source_id(), &source_id);
    }

    #[test]
    fn test_evidence_builder_missing_fields() {
        let source_id = SourceId::new();
        let hash = IntegrityHash::new(HashAlgorithm::Sha256, "a".repeat(64)).unwrap();

        let result = EvidenceReference::builder()
            .original_filename("test.txt")
            .size_bytes(1024)
            .integrity_hash(hash.clone())
            .source_id(source_id)
            .build();
        assert!(result.is_err());

        let result = EvidenceReference::builder()
            .evidence_type(EvidenceType::File)
            .size_bytes(1024)
            .integrity_hash(hash.clone())
            .source_id(source_id)
            .build();
        assert!(result.is_err());
    }

    #[test]
    fn test_evidence_custom_type_required() {
        let source_id = SourceId::new();
        let hash = IntegrityHash::new(HashAlgorithm::Sha256, "a".repeat(64)).unwrap();

        let result = EvidenceReference::builder()
            .evidence_type(EvidenceType::Custom)
            .original_filename("test.txt")
            .size_bytes(1024)
            .integrity_hash(hash.clone())
            .source_id(source_id)
            .build();
        assert!(result.is_err());

        let evidence = EvidenceReference::builder()
            .evidence_type(EvidenceType::Custom)
            .original_filename("test.txt")
            .size_bytes(1024)
            .integrity_hash(hash.clone())
            .source_id(source_id)
            .custom_type("my_custom_evidence")
            .build()
            .unwrap();
        assert_eq!(evidence.custom_type(), Some("my_custom_evidence"));
    }

    #[test]
    fn test_evidence_serialization() {
        let source_id = SourceId::new();
        let hash = IntegrityHash::new(HashAlgorithm::Sha256, "a".repeat(64)).unwrap();

        let evidence = EvidenceReference::builder()
            .evidence_type(EvidenceType::File)
            .original_filename("test.txt")
            .size_bytes(1024)
            .integrity_hash(hash)
            .source_id(source_id)
            .build()
            .unwrap();

        let json = serde_json::to_string(&evidence).unwrap();
        let deserialized: EvidenceReference = serde_json::from_str(&json).unwrap();
        assert_eq!(evidence, deserialized);
    }

    #[test]
    fn test_evidence_type_display() {
        assert_eq!(EvidenceType::File.to_string(), "file");
        assert_eq!(EvidenceType::DiskImage.to_string(), "disk_image");
        assert_eq!(EvidenceType::Custom.to_string(), "custom");
    }

    #[test]
    fn test_evidence_type_from_str() {
        assert_eq!(EvidenceType::from_str("file").unwrap(), EvidenceType::File);
        assert_eq!(
            EvidenceType::from_str("disk_image").unwrap(),
            EvidenceType::DiskImage
        );
        assert!(EvidenceType::from_str("unknown").is_err());
    }
}
