//! Strongly-typed identifiers for Maemstorm entities.
//!
//! This module provides type-safe identifiers that prevent mixing up different
//! entity types while maintaining serialization compatibility and uniqueness guarantees.

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_with::{DeserializeAs, SerializeAs};
use std::fmt;
use std::hash::Hash;
use std::str::FromStr;
use thiserror::Error;
use uuid::Uuid;

/// Error type for identifier operations.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum IdentifierError {
    /// The provided string is not a valid UUID.
    #[error("invalid UUID format: {0}")]
    InvalidUuid(String),

    /// The identifier prefix doesn't match the expected type.
    #[error("identifier prefix mismatch: expected {expected}, got {actual}")]
    PrefixMismatch { expected: String, actual: String },

    /// The identifier string is empty.
    #[error("empty identifier string")]
    Empty,

    /// The identifier string is too long.
    #[error("identifier too long: {0} characters (max 255)")]
    TooLong(usize),
}

/// Trait for types that can be used as identifier prefixes.
pub trait IdentifierPrefix: fmt::Debug + fmt::Display + Clone + Send + Sync + 'static {
    /// The prefix string used for this identifier type.
    const PREFIX: &'static str;

    /// Validate that a string has the correct prefix.
    fn validate_prefix(value: &str) -> std::result::Result<(), IdentifierError> {
        if !value.starts_with(Self::PREFIX) {
            return Err(IdentifierError::PrefixMismatch {
                expected: Self::PREFIX.to_string(),
                actual: value.chars().take(Self::PREFIX.len()).collect(),
            });
        }
        Ok(())
    }
}

/// Macro to define a new strongly-typed identifier.
macro_rules! define_identifier {
    ($name:ident, $prefix:expr, $doc:expr) => {
        #[doc = $doc]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(Uuid);

        impl $name {
            /// Create a new identifier with a random UUID v7 (timestamp-ordered).
            pub fn new() -> Self {
                Self(Uuid::now_v7())
            }

            /// Create a new identifier with a random UUID v4.
            pub fn new_v4() -> Self {
                Self(Uuid::new_v4())
            }

            /// Create an identifier from a raw UUID.
            pub fn from_uuid(uuid: Uuid) -> Self {
                Self(uuid)
            }

            /// Get the underlying UUID.
            pub fn as_uuid(&self) -> Uuid {
                self.0
            }

            /// Get the identifier as a string with prefix.
            pub fn to_prefixed_string(&self) -> String {
                format!("{}{}", $prefix, self.0)
            }

            /// Parse an identifier from a prefixed string.
            pub fn from_prefixed_string(s: &str) -> std::result::Result<Self, IdentifierError> {
                if s.is_empty() {
                    return Err(IdentifierError::Empty);
                }
                if s.len() > 255 {
                    return Err(IdentifierError::TooLong(s.len()));
                }
                if !s.starts_with($prefix) {
                    return Err(IdentifierError::PrefixMismatch {
                        expected: $prefix.to_string(),
                        actual: s.chars().take($prefix.len()).collect(),
                    });
                }
                let uuid_str = &s[$prefix.len()..];
                let uuid = Uuid::from_str(uuid_str)
                    .map_err(|e| IdentifierError::InvalidUuid(e.to_string()))?;
                Ok(Self(uuid))
            }

            /// Create an identifier from a raw UUID string (without prefix).
            pub fn from_uuid_string(s: &str) -> std::result::Result<Self, IdentifierError> {
                let uuid =
                    Uuid::from_str(s).map_err(|e| IdentifierError::InvalidUuid(e.to_string()))?;
                Ok(Self(uuid))
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}{}", $prefix, self.0)
            }
        }

        impl FromStr for $name {
            type Err = IdentifierError;

            fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
                Self::from_prefixed_string(s)
            }
        }

        impl Serialize for $name {
            fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
            where
                S: Serializer,
            {
                serializer.serialize_str(&self.to_prefixed_string())
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
            where
                D: Deserializer<'de>,
            {
                let s = String::deserialize(deserializer)?;
                Self::from_prefixed_string(&s).map_err(serde::de::Error::custom)
            }
        }

        impl IdentifierPrefix for $name {
            const PREFIX: &'static str = $prefix;
        }
    };
}

/// Entity identifier.
define_identifier!(
    EntityId,
    "ent_",
    "Unique identifier for an intelligence entity."
);

/// Relationship identifier.
define_identifier!(
    RelationshipId,
    "rel_",
    "Unique identifier for a relationship between entities."
);

/// Observation identifier.
define_identifier!(
    ObservationId,
    "obs_",
    "Unique identifier for an observation."
);

/// Source identifier.
define_identifier!(
    SourceId,
    "src_",
    "Unique identifier for an information source."
);

/// Evidence identifier.
define_identifier!(
    EvidenceId,
    "evd_",
    "Unique identifier for an evidence record."
);

/// Investigation identifier.
define_identifier!(
    InvestigationId,
    "inv_",
    "Unique identifier for an investigation workspace."
);

/// Collection identifier.
define_identifier!(
    CollectionId,
    "col_",
    "Unique identifier for a collection event."
);

/// Trait for types that can be identified by an ID.
pub trait Identifiable {
    /// The identifier type for this entity.
    type Id: IdentifierPrefix + fmt::Debug + Clone + Send + Sync + 'static;

    /// Get the identifier.
    fn id(&self) -> &Self::Id;
}

/// Serialization helper for identifiers that serializes as a plain UUID string.
#[derive(Debug, Clone, Copy)]
pub struct UuidString;

impl<T: Identifier> SerializeAs<T> for UuidString {
    fn serialize_as<S>(source: &T, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&source.as_uuid().to_string())
    }
}

impl<'de, T: Identifier> DeserializeAs<'de, T> for UuidString {
    fn deserialize_as<D>(deserializer: D) -> std::result::Result<T, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        T::from_uuid_string(&s).map_err(serde::de::Error::custom)
    }
}

/// A trait for types that can serve as generic identifiers.
pub trait Identifier: IdentifierPrefix + fmt::Debug + Clone + Send + Sync + 'static {
    /// Create a new identifier.
    fn new() -> Self;

    /// Create from a UUID.
    fn from_uuid(uuid: Uuid) -> Self;

    /// Get the underlying UUID.
    fn as_uuid(&self) -> Uuid;

    /// Convert to prefixed string.
    fn to_prefixed_string(&self) -> String;

    /// Parse from prefixed string.
    fn from_prefixed_string(s: &str) -> std::result::Result<Self, IdentifierError>
    where
        Self: Sized;

    /// Create from UUID string (without prefix).
    fn from_uuid_string(s: &str) -> std::result::Result<Self, IdentifierError>
    where
        Self: Sized;
}

impl Identifier for EntityId {
    fn new() -> Self {
        Self::new()
    }
    fn from_uuid(uuid: Uuid) -> Self {
        Self::from_uuid(uuid)
    }
    fn as_uuid(&self) -> Uuid {
        self.as_uuid()
    }
    fn to_prefixed_string(&self) -> String {
        self.to_prefixed_string()
    }
    fn from_prefixed_string(s: &str) -> std::result::Result<Self, IdentifierError> {
        Self::from_prefixed_string(s)
    }
    fn from_uuid_string(s: &str) -> std::result::Result<Self, IdentifierError> {
        Self::from_uuid_string(s)
    }
}

impl Identifier for RelationshipId {
    fn new() -> Self {
        Self::new()
    }
    fn from_uuid(uuid: Uuid) -> Self {
        Self::from_uuid(uuid)
    }
    fn as_uuid(&self) -> Uuid {
        self.as_uuid()
    }
    fn to_prefixed_string(&self) -> String {
        self.to_prefixed_string()
    }
    fn from_prefixed_string(s: &str) -> std::result::Result<Self, IdentifierError> {
        Self::from_prefixed_string(s)
    }
    fn from_uuid_string(s: &str) -> std::result::Result<Self, IdentifierError> {
        Self::from_uuid_string(s)
    }
}

impl Identifier for ObservationId {
    fn new() -> Self {
        Self::new()
    }
    fn from_uuid(uuid: Uuid) -> Self {
        Self::from_uuid(uuid)
    }
    fn as_uuid(&self) -> Uuid {
        self.as_uuid()
    }
    fn to_prefixed_string(&self) -> String {
        self.to_prefixed_string()
    }
    fn from_prefixed_string(s: &str) -> std::result::Result<Self, IdentifierError> {
        Self::from_prefixed_string(s)
    }
    fn from_uuid_string(s: &str) -> std::result::Result<Self, IdentifierError> {
        Self::from_uuid_string(s)
    }
}

impl Identifier for SourceId {
    fn new() -> Self {
        Self::new()
    }
    fn from_uuid(uuid: Uuid) -> Self {
        Self::from_uuid(uuid)
    }
    fn as_uuid(&self) -> Uuid {
        self.as_uuid()
    }
    fn to_prefixed_string(&self) -> String {
        self.to_prefixed_string()
    }
    fn from_prefixed_string(s: &str) -> std::result::Result<Self, IdentifierError> {
        Self::from_prefixed_string(s)
    }
    fn from_uuid_string(s: &str) -> std::result::Result<Self, IdentifierError> {
        Self::from_uuid_string(s)
    }
}

impl Identifier for EvidenceId {
    fn new() -> Self {
        Self::new()
    }
    fn from_uuid(uuid: Uuid) -> Self {
        Self::from_uuid(uuid)
    }
    fn as_uuid(&self) -> Uuid {
        self.as_uuid()
    }
    fn to_prefixed_string(&self) -> String {
        self.to_prefixed_string()
    }
    fn from_prefixed_string(s: &str) -> std::result::Result<Self, IdentifierError> {
        Self::from_prefixed_string(s)
    }
    fn from_uuid_string(s: &str) -> std::result::Result<Self, IdentifierError> {
        Self::from_uuid_string(s)
    }
}

impl Identifier for InvestigationId {
    fn new() -> Self {
        Self::new()
    }
    fn from_uuid(uuid: Uuid) -> Self {
        Self::from_uuid(uuid)
    }
    fn as_uuid(&self) -> Uuid {
        self.as_uuid()
    }
    fn to_prefixed_string(&self) -> String {
        self.to_prefixed_string()
    }
    fn from_prefixed_string(s: &str) -> std::result::Result<Self, IdentifierError> {
        Self::from_prefixed_string(s)
    }
    fn from_uuid_string(s: &str) -> std::result::Result<Self, IdentifierError> {
        Self::from_uuid_string(s)
    }
}

impl Identifier for CollectionId {
    fn new() -> Self {
        Self::new()
    }
    fn from_uuid(uuid: Uuid) -> Self {
        Self::from_uuid(uuid)
    }
    fn as_uuid(&self) -> Uuid {
        self.as_uuid()
    }
    fn to_prefixed_string(&self) -> String {
        self.to_prefixed_string()
    }
    fn from_prefixed_string(s: &str) -> std::result::Result<Self, IdentifierError> {
        Self::from_prefixed_string(s)
    }
    fn from_uuid_string(s: &str) -> std::result::Result<Self, IdentifierError> {
        Self::from_uuid_string(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_entity_id_creation() {
        let id = EntityId::new();
        let id2 = EntityId::new();
        assert_ne!(id, id2);
        assert!(id.to_string().starts_with("ent_"));
    }

    #[test]
    fn test_entity_id_from_string() {
        let id = EntityId::new();
        let s = id.to_string();
        let parsed = EntityId::from_str(&s).unwrap();
        assert_eq!(id, parsed);
    }

    #[test]
    fn test_entity_id_invalid_prefix() {
        let result = EntityId::from_str("rel_12345678-1234-1234-1234-123456789012");
        assert!(matches!(
            result,
            Err(IdentifierError::PrefixMismatch { .. })
        ));
    }

    #[test]
    fn test_entity_id_invalid_uuid() {
        let result = EntityId::from_str("ent_not-a-uuid");
        assert!(matches!(result, Err(IdentifierError::InvalidUuid(_))));
    }

    #[test]
    fn test_entity_id_empty() {
        let result = EntityId::from_str("");
        assert!(matches!(result, Err(IdentifierError::Empty)));
    }

    #[test]
    fn test_entity_id_too_long() {
        let long = "ent_".to_string() + &"a".repeat(300);
        let result = EntityId::from_str(&long);
        assert!(matches!(result, Err(IdentifierError::TooLong(_))));
    }

    #[test]
    fn test_entity_id_serialization() {
        let id = EntityId::new();
        let json = serde_json::to_string(&id).unwrap();
        assert!(json.starts_with("\"ent_"));
        let deserialized: EntityId = serde_json::from_str(&json).unwrap();
        assert_eq!(id, deserialized);
    }

    #[test]
    fn test_all_identifier_types() {
        let ids = [
            EntityId::new().to_string(),
            RelationshipId::new().to_string(),
            ObservationId::new().to_string(),
            SourceId::new().to_string(),
            EvidenceId::new().to_string(),
            InvestigationId::new().to_string(),
            CollectionId::new().to_string(),
        ];

        for (i, id) in ids.iter().enumerate() {
            assert!(
                id.contains('_'),
                "ID {} should contain prefix separator: {}",
                i,
                id
            );
        }

        // All should be unique
        for i in 0..ids.len() {
            for j in i + 1..ids.len() {
                assert_ne!(ids[i], ids[j]);
            }
        }
    }

    #[test]
    fn test_identifier_prefix_trait() {
        assert_eq!(EntityId::PREFIX, "ent_");
        assert_eq!(RelationshipId::PREFIX, "rel_");
        assert_eq!(ObservationId::PREFIX, "obs_");
        assert_eq!(SourceId::PREFIX, "src_");
        assert_eq!(EvidenceId::PREFIX, "evd_");
        assert_eq!(InvestigationId::PREFIX, "inv_");
        assert_eq!(CollectionId::PREFIX, "col_");
    }
}
