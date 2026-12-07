//! Provenance tracking for Maemstorm intelligence.
//!
//! Provides source references, collection metadata, and confidence assessments
//! to ensure information never loses its origin.

pub mod collection;
pub mod confidence;
pub mod source;

pub use collection::{Collection, CollectionBuilder, CollectionMethod};
pub use confidence::{Confidence, ConfidenceBuilder, ConfidenceLevel};
pub use source::{Source, SourceBuilder, SourceReliability, SourceType};
