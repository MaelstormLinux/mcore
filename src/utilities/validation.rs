//! Validation utilities for Maemstorm.
//!
//! Provides validation functions for identifiers, URLs, timestamps,
//! entities, and other data structures.

use crate::error::{Error, Result};
use crate::intelligence::entity::{Entity, EntityType};
use crate::provenance::source::Source;
use crate::types::identifiers::{
    EntityId, EvidenceId, IdentifierError, IdentifierPrefix, InvestigationId, ObservationId,
    RelationshipId, SourceId,
};
use crate::types::timestamps::Timestamp;
use std::fmt;
use std::str::FromStr;

/// Validation error with context.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ValidationError {
    #[error("invalid identifier: {0}")]
    InvalidIdentifier(String),

    #[error("invalid URL: {0}")]
    InvalidUrl(String),

    #[error("invalid timestamp: {0}")]
    InvalidTimestamp(String),

    #[error("invalid entity: {0}")]
    InvalidEntity(String),

    #[error("invalid source: {0}")]
    InvalidSource(String),

    #[error("missing required field: {0}")]
    MissingField(String),

    #[error("field value invalid: {field}: {reason}")]
    InvalidField { field: String, reason: String },

    #[error("validation failed: {0}")]
    Other(String),
}

impl ValidationError {
    pub fn invalid_identifier(msg: impl Into<String>) -> Self {
        Self::InvalidIdentifier(msg.into())
    }

    pub fn invalid_url(msg: impl Into<String>) -> Self {
        Self::InvalidUrl(msg.into())
    }

    pub fn invalid_timestamp(msg: impl Into<String>) -> Self {
        Self::InvalidTimestamp(msg.into())
    }

    pub fn invalid_entity(msg: impl Into<String>) -> Self {
        Self::InvalidEntity(msg.into())
    }

    pub fn invalid_source(msg: impl Into<String>) -> Self {
        Self::InvalidSource(msg.into())
    }

    pub fn missing_field(field: impl Into<String>) -> Self {
        Self::MissingField(field.into())
    }

    pub fn invalid_field(field: impl Into<String>, reason: impl Into<String>) -> Self {
        Self::InvalidField {
            field: field.into(),
            reason: reason.into(),
        }
    }

    pub fn other(msg: impl Into<String>) -> Self {
        Self::Other(msg.into())
    }
}

/// Validation result type.
pub type ValidationResult<T> = std::result::Result<T, ValidationError>;

/// Validate an identifier string.
pub fn validate_identifier(s: &str) -> ValidationResult<()> {
    if s.is_empty() {
        return Err(ValidationError::invalid_identifier("empty identifier"));
    }
    if s.len() > 255 {
        return Err(ValidationError::invalid_identifier("identifier too long"));
    }

    // Try parsing as each identifier type
    let prefixes = [
        EntityId::PREFIX,
        RelationshipId::PREFIX,
        ObservationId::PREFIX,
        SourceId::PREFIX,
        EvidenceId::PREFIX,
        InvestigationId::PREFIX,
    ];

    let has_valid_prefix = prefixes.iter().any(|p| s.starts_with(p));
    if !has_valid_prefix {
        return Err(ValidationError::invalid_identifier("invalid prefix"));
    }

    // Try to parse as the appropriate type
    if s.starts_with(EntityId::PREFIX) {
        EntityId::from_str(s).map_err(|e| ValidationError::invalid_identifier(e.to_string()))?;
    } else if s.starts_with(RelationshipId::PREFIX) {
        RelationshipId::from_str(s)
            .map_err(|e| ValidationError::invalid_identifier(e.to_string()))?;
    } else if s.starts_with(ObservationId::PREFIX) {
        ObservationId::from_str(s)
            .map_err(|e| ValidationError::invalid_identifier(e.to_string()))?;
    } else if s.starts_with(SourceId::PREFIX) {
        SourceId::from_str(s).map_err(|e| ValidationError::invalid_identifier(e.to_string()))?;
    } else if s.starts_with(EvidenceId::PREFIX) {
        EvidenceId::from_str(s).map_err(|e| ValidationError::invalid_identifier(e.to_string()))?;
    } else if s.starts_with(InvestigationId::PREFIX) {
        InvestigationId::from_str(s)
            .map_err(|e| ValidationError::invalid_identifier(e.to_string()))?;
    }

    Ok(())
}

/// Validate a URL string.
pub fn validate_url(s: &str) -> ValidationResult<()> {
    if s.is_empty() {
        return Err(ValidationError::invalid_url("empty URL"));
    }
    url::Url::parse(s).map_err(|e| ValidationError::invalid_url(e.to_string()))?;
    Ok(())
}

/// Validate a timestamp string (RFC3339).
pub fn validate_timestamp(s: &str) -> ValidationResult<()> {
    if s.is_empty() {
        return Err(ValidationError::invalid_timestamp("empty timestamp"));
    }
    Timestamp::from_rfc3339(s).map_err(|e| ValidationError::invalid_timestamp(e.to_string()))?;
    Ok(())
}

/// Validate an entity.
pub fn validate_entity(entity: &Entity) -> ValidationResult<()> {
    if entity.name.trim().is_empty() {
        return Err(ValidationError::invalid_entity(
            "entity name cannot be empty",
        ));
    }

    if entity.name.len() > 500 {
        return Err(ValidationError::invalid_entity("entity name too long"));
    }

    // Validate entity type specific rules
    match entity.entity_type {
        EntityType::Domain => {
            if let Some(domain_attr) = entity.attribute("domain") {
                if let Some(domain) = domain_attr.value().as_string() {
                    validate_domain(domain)?;
                }
            } else {
                // Name should be a valid domain
                validate_domain(&entity.name)?;
            }
        }
        EntityType::IpAddress => {
            if let Some(ip_attr) = entity.attribute("ip") {
                if let Some(ip) = ip_attr.value().as_string() {
                    validate_ip(ip)?;
                }
            } else {
                validate_ip(&entity.name)?;
            }
        }
        EntityType::Email => {
            if let Some(email_attr) = entity.attribute("email") {
                if let Some(email) = email_attr.value().as_string() {
                    validate_email(email)?;
                }
            } else {
                validate_email(&entity.name)?;
            }
        }
        EntityType::Url => {
            if let Some(url_attr) = entity.attribute("url") {
                if let Some(url) = url_attr.value().as_string() {
                    validate_url(url)?;
                }
            } else {
                validate_url(&entity.name)?;
            }
        }
        _ => {}
    }

    // Validate attributes
    for (key, _attr) in entity.attributes() {
        if key.is_empty() {
            return Err(ValidationError::invalid_entity(
                "attribute key cannot be empty",
            ));
        }
        if key.len() > 100 {
            return Err(ValidationError::invalid_entity("attribute key too long"));
        }
    }

    // Validate source IDs
    for source_id in entity.source_ids() {
        validate_identifier(&source_id.to_string())?;
    }

    Ok(())
}

/// Validate a source.
pub fn validate_source(source: &Source) -> ValidationResult<()> {
    if source.name.trim().is_empty() {
        return Err(ValidationError::invalid_source(
            "source name cannot be empty",
        ));
    }

    if source.name.len() > 500 {
        return Err(ValidationError::invalid_source("source name too long"));
    }

    if let Some(url) = source.url() {
        validate_url(url.as_str())?;
    }

    Ok(())
}

/// Validate a domain name.
pub fn validate_domain(domain: &str) -> ValidationResult<()> {
    if domain.is_empty() {
        return Err(ValidationError::invalid_field("domain", "empty domain"));
    }
    if domain.len() > 253 {
        return Err(ValidationError::invalid_field("domain", "domain too long"));
    }

    // Basic domain validation
    let labels: Vec<&str> = domain.split('.').collect();
    for label in labels {
        if label.is_empty() || label.len() > 63 {
            return Err(ValidationError::invalid_field(
                "domain",
                "invalid label length",
            ));
        }
        if label.starts_with('-') || label.ends_with('-') {
            return Err(ValidationError::invalid_field(
                "domain",
                "label cannot start or end with hyphen",
            ));
        }
        if !label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            return Err(ValidationError::invalid_field(
                "domain",
                "invalid characters in label",
            ));
        }
    }

    Ok(())
}

/// Validate an IP address.
pub fn validate_ip(ip: &str) -> ValidationResult<()> {
    if ip.is_empty() {
        return Err(ValidationError::invalid_field("ip", "empty IP"));
    }

    // Try parsing as IPv4 or IPv6
    if ip.parse::<std::net::IpAddr>().is_err() {
        return Err(ValidationError::invalid_field(
            "ip",
            "invalid IP address format",
        ));
    }

    Ok(())
}

/// Validate an email address.
pub fn validate_email(email: &str) -> ValidationResult<()> {
    if email.is_empty() {
        return Err(ValidationError::invalid_field("email", "empty email"));
    }
    if email.len() > 254 {
        return Err(ValidationError::invalid_field("email", "email too long"));
    }

    // Basic email validation
    let parts: Vec<&str> = email.split('@').collect();
    if parts.len() != 2 {
        return Err(ValidationError::invalid_field(
            "email",
            "invalid email format",
        ));
    }

    let local = parts[0];
    let domain = parts[1];

    if local.is_empty() || local.len() > 64 {
        return Err(ValidationError::invalid_field(
            "email",
            "invalid local part",
        ));
    }

    validate_domain(domain)?;

    Ok(())
}

/// Validate a hash string (hex).
pub fn validate_hash(hash: &str, expected_len: usize) -> ValidationResult<()> {
    if hash.len() != expected_len {
        return Err(ValidationError::invalid_field(
            "hash",
            format!("expected {} chars, got {}", expected_len, hash.len()),
        ));
    }
    if !hash.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(ValidationError::invalid_field(
            "hash",
            "invalid hex characters",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intelligence::entity::{Entity, EntityType};
    use crate::provenance::source::{Source, SourceType};
    use crate::types::identifiers::{EntityId, SourceId};
    use crate::types::timestamps::Timestamp;

    #[test]
    fn test_validate_identifier() {
        let id = EntityId::new();
        assert!(validate_identifier(&id.to_string()).is_ok());

        assert!(validate_identifier("").is_err());
        assert!(validate_identifier("invalid").is_err());
        assert!(validate_identifier("ent_invalid-uuid").is_err());
    }

    #[test]
    fn test_validate_url() {
        assert!(validate_url("https://example.org").is_ok());
        assert!(validate_url("http://localhost:8080").is_ok());
        assert!(validate_url("").is_err());
        assert!(validate_url("not-a-url").is_err());
    }

    #[test]
    fn test_validate_timestamp() {
        let ts = Timestamp::from_unix(1609459200);
        assert!(validate_timestamp(&ts.to_rfc3339()).is_ok());

        assert!(validate_timestamp("").is_err());
        assert!(validate_timestamp("not-a-timestamp").is_err());
    }

    #[test]
    fn test_validate_entity() {
        let entity = Entity::builder()
            .entity_type(EntityType::Domain)
            .name("example.org")
            .build()
            .unwrap();
        assert!(validate_entity(&entity).is_ok());

        // Empty name
        let mut entity = entity.clone();
        entity.name = "".to_string();
        assert!(validate_entity(&entity).is_err());
    }

    #[test]
    fn test_validate_source() {
        let source = Source::builder()
            .source_type(SourceType::Web)
            .name("Test")
            .url_str("https://example.org")
            .unwrap()
            .build()
            .unwrap();
        assert!(validate_source(&source).is_ok());

        // Empty name
        let source = Source::builder()
            .source_type(SourceType::Web)
            .name("")
            .build()
            .unwrap();
        assert!(validate_source(&source).is_err());
    }

    #[test]
    fn test_validate_domain() {
        assert!(validate_domain("example.org").is_ok());
        assert!(validate_domain("sub.example.org").is_ok());
        assert!(validate_domain("a-b.example.org").is_ok());

        assert!(validate_domain("").is_err());
        assert!(validate_domain("-example.org").is_err());
        assert!(validate_domain("example-.org").is_err());
        assert!(validate_domain("example..org").is_err());
        assert!(validate_domain("example.org ").is_err()); // trailing space
    }

    #[test]
    fn test_validate_ip() {
        assert!(validate_ip("192.0.2.1").is_ok());
        assert!(validate_ip("2001:db8::1").is_ok());
        assert!(validate_ip("::1").is_ok());
        assert!(validate_ip("127.0.0.1").is_ok());

        assert!(validate_ip("").is_err());
        assert!(validate_ip("not-an-ip").is_err());
        assert!(validate_ip("999.999.999.999").is_err());
    }

    #[test]
    fn test_validate_email() {
        assert!(validate_email("user@example.org").is_ok());
        assert!(validate_email("user.name@example.org").is_ok());
        assert!(validate_email("user+tag@example.org").is_ok());

        assert!(validate_email("").is_err());
        assert!(validate_email("invalid").is_err());
        assert!(validate_email("@example.org").is_err());
        assert!(validate_email("user@").is_err());
        assert!(validate_email("user@-example.org").is_err());
    }

    #[test]
    fn test_validate_hash() {
        assert!(validate_hash(&"a".repeat(64), 64).is_ok());
        assert!(validate_hash(&"a".repeat(128), 128).is_ok());

        assert!(validate_hash("abc", 64).is_err());
        assert!(validate_hash(&"g".repeat(64), 64).is_err());
    }
}
