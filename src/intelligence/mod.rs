//! Intelligence data model for Maemstorm.
//!
//! Provides the core data structures for entities, relationships,
//! observations, and attributes that form the intelligence graph.

pub mod attribute;
pub mod entity;
pub mod observation;
pub mod relationship;

pub use attribute::{Attribute, AttributeBuilder, AttributeValue};
pub use entity::{Entity, EntityBuilder, EntityType};
pub use observation::{Observation, ObservationBuilder, ObservationType};
pub use relationship::{Relationship, RelationshipBuilder, RelationshipType};
