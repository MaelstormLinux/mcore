//! Core type definitions for mcore.
//!
//! This module provides strongly-typed identifiers, timestamps, and versioning
//! that form the foundation of the Maemstorm data model.

pub mod identifiers;
pub mod timestamps;
pub mod version;

pub use identifiers::{
    CollectionId, EntityId, EvidenceId, Identifier, IdentifierError, InvestigationId,
    ObservationId, RelationshipId, SourceId,
};
pub use timestamps::{Timestamp, TimestampRange};
pub use version::{SchemaVersion, Versioned, VersionedError};
