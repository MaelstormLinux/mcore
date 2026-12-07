//! Error types and result aliases for mcore.

use std::fmt;
use thiserror::Error;

/// Result type alias for mcore operations.
pub type Result<T> = std::result::Result<T, Error>;

/// Comprehensive error type for mcore operations.
#[derive(Debug, Error)]
pub enum Error {
    /// Invalid identifier format or value.
    #[error("invalid identifier: {0}")]
    InvalidIdentifier(String),

    /// Invalid timestamp format or value.
    #[error("invalid timestamp: {0}")]
    InvalidTimestamp(String),

    /// Invalid URL format or value.
    #[error("invalid URL: {0}")]
    InvalidUrl(String),

    /// Invalid entity structure or content.
    #[error("invalid entity: {0}")]
    InvalidEntity(String),

    /// Invalid relationship structure or content.
    #[error("invalid relationship: {0}")]
    InvalidRelationship(String),

    /// Invalid observation structure or content.
    #[error("invalid observation: {0}")]
    InvalidObservation(String),

    /// Invalid attribute structure or content.
    #[error("invalid attribute: {0}")]
    InvalidAttribute(String),

    /// Invalid source structure or content.
    #[error("invalid source: {0}")]
    InvalidSource(String),

    /// Invalid collection structure or content.
    #[error("invalid collection: {0}")]
    InvalidCollection(String),

    /// Invalid confidence assessment.
    #[error("invalid confidence: {0}")]
    InvalidConfidence(String),

    /// Invalid evidence reference or integrity data.
    #[error("invalid evidence: {0}")]
    InvalidEvidence(String),

    /// Integrity verification failed.
    #[error("integrity verification failed: expected {expected}, got {actual}")]
    IntegrityMismatch {
        /// Expected hash value.
        expected: String,
        /// Actual hash value.
        actual: String,
    },

    /// File I/O error during evidence operations.
    #[error("file I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// Serialization error.
    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    /// Schema validation error.
    #[error("schema validation error: {0}")]
    SchemaValidation(String),

    /// Schema version incompatibility.
    #[error("schema version incompatible: {0}")]
    SchemaVersionMismatch(String),

    /// Unsupported schema version.
    #[error("unsupported schema version: {0}")]
    UnsupportedSchemaVersion(String),

    /// Validation error with details.
    #[error("validation failed: {0}")]
    Validation(String),

    /// URL parsing error.
    #[error("URL parsing error: {0}")]
    UrlParse(#[from] url::ParseError),

    /// UUID parsing error.
    #[error("UUID parsing error: {0}")]
    UuidParse(#[from] uuid::Error),

    /// Time parsing error.
    #[error("time parsing error: {0}")]
    TimeParse(#[from] time::error::Parse),

    /// Chrono parsing error.
    #[error("chrono parsing error: {0}")]
    ChronoParse(#[from] chrono::ParseError),

    /// Generic error with context.
    #[error("{0}")]
    Other(String),
}

impl Error {
    /// Create an invalid identifier error.
    pub fn invalid_identifier(msg: impl Into<String>) -> Self {
        Self::InvalidIdentifier(msg.into())
    }

    /// Create an invalid timestamp error.
    pub fn invalid_timestamp(msg: impl Into<String>) -> Self {
        Self::InvalidTimestamp(msg.into())
    }

    /// Create an invalid URL error.
    pub fn invalid_url(msg: impl Into<String>) -> Self {
        Self::InvalidUrl(msg.into())
    }

    /// Create an invalid entity error.
    pub fn invalid_entity(msg: impl Into<String>) -> Self {
        Self::InvalidEntity(msg.into())
    }

    /// Create an invalid relationship error.
    pub fn invalid_relationship(msg: impl Into<String>) -> Self {
        Self::InvalidRelationship(msg.into())
    }

    /// Create an invalid observation error.
    pub fn invalid_observation(msg: impl Into<String>) -> Self {
        Self::InvalidObservation(msg.into())
    }

    /// Create an invalid attribute error.
    pub fn invalid_attribute(msg: impl Into<String>) -> Self {
        Self::InvalidAttribute(msg.into())
    }

    /// Create an invalid source error.
    pub fn invalid_source(msg: impl Into<String>) -> Self {
        Self::InvalidSource(msg.into())
    }

    /// Create an invalid collection error.
    pub fn invalid_collection(msg: impl Into<String>) -> Self {
        Self::InvalidCollection(msg.into())
    }

    /// Create an invalid confidence error.
    pub fn invalid_confidence(msg: impl Into<String>) -> Self {
        Self::InvalidConfidence(msg.into())
    }

    /// Create an invalid evidence error.
    pub fn invalid_evidence(msg: impl Into<String>) -> Self {
        Self::InvalidEvidence(msg.into())
    }

    /// Create a schema validation error.
    pub fn schema_validation(msg: impl Into<String>) -> Self {
        Self::SchemaValidation(msg.into())
    }

    /// Create a schema version mismatch error.
    pub fn schema_version_mismatch(msg: impl Into<String>) -> Self {
        Self::SchemaVersionMismatch(msg.into())
    }

    /// Create an unsupported schema version error.
    pub fn unsupported_schema_version(msg: impl Into<String>) -> Self {
        Self::UnsupportedSchemaVersion(msg.into())
    }

    /// Create a validation error.
    pub fn validation(msg: impl Into<String>) -> Self {
        Self::Validation(msg.into())
    }

    /// Create a generic error.
    pub fn other(msg: impl Into<String>) -> Self {
        Self::Other(msg.into())
    }
}

impl From<fmt::Error> for Error {
    fn from(err: fmt::Error) -> Self {
        Self::Other(err.to_string())
    }
}

impl From<validator::ValidationErrors> for Error {
    fn from(err: validator::ValidationErrors) -> Self {
        Self::Validation(err.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_creation() {
        let err = Error::invalid_identifier("test");
        assert!(matches!(err, Error::InvalidIdentifier(_)));

        let err = Error::invalid_timestamp("test");
        assert!(matches!(err, Error::InvalidTimestamp(_)));

        let err = Error::validation("test");
        assert!(matches!(err, Error::Validation(_)));
    }

    #[test]
    fn error_display() {
        let err = Error::IntegrityMismatch {
            expected: "abc".to_string(),
            actual: "def".to_string(),
        };
        let msg = err.to_string();
        assert!(msg.contains("abc"));
        assert!(msg.contains("def"));
    }
}
