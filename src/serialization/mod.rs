//! Serialization and schema management for Maemstorm.
//!
//! Provides consistent serialization for all Maemstorm utilities with
//! explicit schema versioning and compatibility checks.

pub mod schema;

pub use crate::types::version::SchemaCompatibility;
pub use schema::{Schema, SchemaRegistry};
