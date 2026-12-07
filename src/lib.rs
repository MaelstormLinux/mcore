//! Maemstorm Core (mcore) - Foundational shared library for the Maemstorm intelligence ecosystem.
//!
//! This crate provides the common data structures, identifiers, provenance tracking,
//! evidence integrity primitives, serialization, and validation utilities used by
//! all Maemstorm utilities.
//!
//! # Modules
//!
//! - [`error`] - Error types and result aliases
//! - [`types`] - Core type definitions including identifiers, timestamps, and versioning
//! - [`intelligence`] - Intelligence data model (entities, relationships, observations, attributes)
//! - [`provenance`] - Provenance tracking (sources, collections, confidence assessments)
//! - [`evidence`] - Evidence integrity (references, hashing, verification)
//! - [`serialization`] - Serialization schemas and version management
//! - [`utilities`] - Validation and normalization utilities
//!
//! # Example
//!
//! ```rust
//! use mcore::{
//!     Entity,
//!     EntityType,
//!     Source,
//!     Observation,
//!     Identifier,
//! };
//!
//! fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let source = Source::new("https://example.org".to_string())?;
//!
//!     let entity = Entity::builder()
//!         .entity_type(EntityType::Domain)
//!         .name("example.org")
//!         .source(source.id())
//!         .build()?;
//!
//!     println!("Created entity: {:#?}", entity);
//!     Ok(())
//! }
//! ```

#![warn(missing_docs)]
#![warn(clippy::all)]
#![warn(clippy::pedantic)]
#![allow(clippy::module_name_repetitions)]
#![allow(clippy::must_use_candidate)]
#![allow(clippy::missing_errors_doc)]
#![allow(clippy::missing_panics_doc)]
#![allow(clippy::return_self_not_must_use)]
#![allow(clippy::uninlined_format_args)]
#![allow(clippy::doc_markdown)]
#![allow(clippy::cast_possible_wrap)]
#![allow(clippy::unnecessary_literal_bound)]
#![allow(clippy::if_same_then_else)]
#![allow(clippy::collapsible_if)]
#![allow(clippy::redundant_closure_for_method_calls)]
#![allow(clippy::unused_self)]
#![allow(missing_docs)]

// Ensure doc tests in README.md get run
#[cfg(any(doc, doctest))]
#[doc = include_str!("../README.md")]
mod test_readme {}

pub mod error;
pub mod evidence;
pub mod intelligence;
pub mod provenance;
pub mod serialization;
pub mod types;
pub mod utilities;

// Re-export core types for ergonomic access
pub use error::{Error, Result};
pub use evidence::{
    integrity::{HashAlgorithm, IntegrityHash, verify_integrity},
    reference::{EvidenceBuilder, EvidenceReference, EvidenceType},
};
pub use intelligence::{
    attribute::{Attribute, AttributeBuilder, AttributeValue},
    entity::{Entity, EntityBuilder, EntityType},
    observation::{Observation, ObservationBuilder, ObservationType},
    relationship::{Relationship, RelationshipBuilder, RelationshipType},
};
pub use provenance::{
    collection::{Collection, CollectionBuilder, CollectionMethod},
    confidence::{Confidence, ConfidenceBuilder, ConfidenceLevel},
    source::{Source, SourceBuilder, SourceReliability, SourceType},
};
pub use serialization::schema::{Schema, SchemaRegistry};
pub use types::{
    identifiers::{
        CollectionId, EntityId, EvidenceId, Identifier, InvestigationId, ObservationId,
        RelationshipId, SourceId,
    },
    timestamps::{Timestamp, TimestampRange},
    version::{SchemaCompatibility, SchemaVersion, Versioned},
};
pub use utilities::{
    normalization::{
        Normalization, NormalizedValue, normalize_domain, normalize_email, normalize_ip,
        normalize_string, normalize_url,
    },
    validation::{
        ValidationError, ValidationResult, validate_domain, validate_email, validate_entity,
        validate_hash, validate_identifier, validate_ip, validate_source, validate_timestamp,
        validate_url,
    },
};
