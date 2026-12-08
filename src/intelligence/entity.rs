//! Entity data model for Maemstorm intelligence.
//!
//! Entities are the primary nodes in the intelligence graph, representing
//! real-world objects such as domains, IPs, people, organizations, etc.

use crate::error::{Error, Result};
use crate::intelligence::attribute::Attribute;
use crate::types::identifiers::EntityId;
use crate::types::timestamps::Timestamp;
use crate::types::version::{SchemaVersion, Versioned};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::fmt;
use validator::Validate;

/// Entity type classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityType {
    /// Internet domain name.
    Domain,
    /// IP address (v4 or v6).
    IpAddress,
    /// Autonomous System Number.
    Asn,
    /// Email address.
    Email,
    /// Person name.
    Person,
    /// Organization or company.
    Organization,
    /// Physical location.
    Location,
    /// Document or file.
    Document,
    /// Cryptocurrency address.
    CryptoAddress,
    /// Social media handle.
    SocialHandle,
    /// Phone number.
    PhoneNumber,
    /// URL.
    Url,
    /// Hash (file, certificate, etc.).
    Hash,
    /// Certificate (SSL/TLS, etc.).
    Certificate,
    /// Vulnerability (CVE, etc.).
    Vulnerability,
    /// Malware family or sample.
    Malware,
    /// Threat actor or group.
    ThreatActor,
    /// Campaign or operation.
    Campaign,
    /// Infrastructure (server, hosting, etc.).
    Infrastructure,
    /// Custom/extensible type.
    Custom,
}

impl fmt::Display for EntityType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            EntityType::Domain => "domain",
            EntityType::IpAddress => "ip_address",
            EntityType::Asn => "asn",
            EntityType::Email => "email",
            EntityType::Person => "person",
            EntityType::Organization => "organization",
            EntityType::Location => "location",
            EntityType::Document => "document",
            EntityType::CryptoAddress => "crypto_address",
            EntityType::SocialHandle => "social_handle",
            EntityType::PhoneNumber => "phone_number",
            EntityType::Url => "url",
            EntityType::Hash => "hash",
            EntityType::Certificate => "certificate",
            EntityType::Vulnerability => "vulnerability",
            EntityType::Malware => "malware",
            EntityType::ThreatActor => "threat_actor",
            EntityType::Campaign => "campaign",
            EntityType::Infrastructure => "infrastructure",
            EntityType::Custom => "custom",
        };
        write!(f, "{}", s)
    }
}

impl std::str::FromStr for EntityType {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "domain" => Ok(EntityType::Domain),
            "ip_address" | "ip" => Ok(EntityType::IpAddress),
            "asn" => Ok(EntityType::Asn),
            "email" => Ok(EntityType::Email),
            "person" => Ok(EntityType::Person),
            "organization" | "org" => Ok(EntityType::Organization),
            "location" => Ok(EntityType::Location),
            "document" => Ok(EntityType::Document),
            "crypto_address" => Ok(EntityType::CryptoAddress),
            "social_handle" => Ok(EntityType::SocialHandle),
            "phone_number" => Ok(EntityType::PhoneNumber),
            "url" => Ok(EntityType::Url),
            "hash" => Ok(EntityType::Hash),
            "certificate" => Ok(EntityType::Certificate),
            "vulnerability" | "cve" => Ok(EntityType::Vulnerability),
            "malware" => Ok(EntityType::Malware),
            "threat_actor" => Ok(EntityType::ThreatActor),
            "campaign" => Ok(EntityType::Campaign),
            "infrastructure" => Ok(EntityType::Infrastructure),
            "custom" => Ok(EntityType::Custom),
            _ => Err(Error::invalid_entity(format!("unknown entity type: {}", s))),
        }
    }
}

/// An intelligence entity representing a real-world object.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Validate)]
#[serde(rename_all = "snake_case")]
pub struct Entity {
    /// Unique identifier.
    pub id: EntityId,
    /// Entity type classification.
    pub entity_type: EntityType,
    /// Human-readable display name.
    pub name: String,
    /// Optional description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Entity attributes (key-value pairs).
    #[serde(default)]
    pub attributes: IndexMap<String, Attribute>,
    /// Source identifiers that contributed to this entity.
    #[serde(default)]
    pub source_ids: Vec<crate::types::identifiers::SourceId>,
    /// Creation timestamp.
    pub created_at: Timestamp,
    /// Last modification timestamp.
    pub updated_at: Timestamp,
    /// Schema version for this entity.
    #[serde(default = "SchemaVersion::default")]
    pub schema_version: SchemaVersion,
    /// Optional custom type string (for EntityType::Custom).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_type: Option<String>,
}

impl Entity {
    /// Get a builder for constructing an Entity.
    pub fn builder() -> EntityBuilder {
        EntityBuilder::default()
    }

    /// Get the entity's unique identifier.
    pub fn id(&self) -> &EntityId {
        &self.id
    }

    /// Get the entity type.
    pub fn entity_type(&self) -> EntityType {
        self.entity_type
    }

    /// Get the entity's display name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Get the entity's description.
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// Get the entity's attributes.
    pub fn attributes(&self) -> &IndexMap<String, Attribute> {
        &self.attributes
    }

    /// Get a specific attribute by key.
    pub fn attribute(&self, key: &str) -> Option<&Attribute> {
        self.attributes.get(key)
    }

    /// Get the entity's source IDs.
    pub fn source_ids(&self) -> &[crate::types::identifiers::SourceId] {
        &self.source_ids
    }

    /// Get the creation timestamp.
    pub fn created_at(&self) -> Timestamp {
        self.created_at
    }

    /// Get the last updated timestamp.
    pub fn updated_at(&self) -> Timestamp {
        self.updated_at
    }

    /// Get the schema version.
    pub fn schema_version(&self) -> SchemaVersion {
        self.schema_version
    }

    /// Get the custom type string.
    pub fn custom_type(&self) -> Option<&str> {
        self.custom_type.as_deref()
    }

    /// Add an attribute to this entity (mutable).
    pub fn add_attribute(&mut self, attribute: Attribute) {
        self.attributes.insert(attribute.key.clone(), attribute);
        self.updated_at = Timestamp::now();
    }

    /// Add a source ID to this entity (mutable).
    pub fn add_source_id(&mut self, source_id: crate::types::identifiers::SourceId) {
        if !self.source_ids.contains(&source_id) {
            self.source_ids.push(source_id);
            self.updated_at = Timestamp::now();
        }
    }

    /// Set the description (mutable).
    pub fn set_description(&mut self, description: Option<String>) {
        self.description = description;
        self.updated_at = Timestamp::now();
    }

    /// Set the name (mutable).
    pub fn set_name(&mut self, name: String) {
        self.name = name;
        self.updated_at = Timestamp::now();
    }
}

impl Versioned for Entity {
    fn schema_version(&self) -> SchemaVersion {
        self.schema_version
    }
}

impl fmt::Display for Entity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({}) [{}]", self.name, self.entity_type, self.id)
    }
}

/// Builder for constructing Entity instances.
#[derive(Debug, Default, Clone)]
pub struct EntityBuilder {
    id: Option<EntityId>,
    entity_type: Option<EntityType>,
    name: Option<String>,
    description: Option<String>,
    attributes: IndexMap<String, Attribute>,
    source_ids: Vec<crate::types::identifiers::SourceId>,
    created_at: Option<Timestamp>,
    updated_at: Option<Timestamp>,
    custom_type: Option<String>,
}

impl EntityBuilder {
    /// Set the entity ID (generated if not provided).
    pub fn id(mut self, id: EntityId) -> Self {
        self.id = Some(id);
        self
    }

    /// Set the entity type (required).
    pub fn entity_type(mut self, entity_type: EntityType) -> Self {
        self.entity_type = Some(entity_type);
        self
    }

    /// Set the entity name (required).
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Set the description.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Add an attribute.
    pub fn attribute(mut self, attribute: Attribute) -> Self {
        self.attributes.insert(attribute.key.clone(), attribute);
        self
    }

    /// Add multiple attributes.
    pub fn attributes(mut self, attributes: impl IntoIterator<Item = Attribute>) -> Self {
        for attr in attributes {
            self.attributes.insert(attr.key.clone(), attr);
        }
        self
    }

    /// Add a source ID.
    pub fn source(mut self, source_id: crate::types::identifiers::SourceId) -> Self {
        self.source_ids.push(source_id);
        self
    }

    /// Add multiple source IDs.
    pub fn sources(
        mut self,
        source_ids: impl IntoIterator<Item = crate::types::identifiers::SourceId>,
    ) -> Self {
        self.source_ids.extend(source_ids);
        self
    }

    /// Set the creation timestamp (defaults to now).
    pub fn created_at(mut self, created_at: Timestamp) -> Self {
        self.created_at = Some(created_at);
        self
    }

    /// Set the updated timestamp (defaults to now).
    pub fn updated_at(mut self, updated_at: Timestamp) -> Self {
        self.updated_at = Some(updated_at);
        self
    }

    /// Set the custom type string (for EntityType::Custom).
    pub fn custom_type(mut self, custom_type: impl Into<String>) -> Self {
        self.custom_type = Some(custom_type.into());
        self
    }

    /// Build the entity.
    pub fn build(self) -> Result<Entity> {
        let id = self.id.unwrap_or_default();
        let entity_type = self
            .entity_type
            .ok_or_else(|| Error::invalid_entity("entity_type is required"))?;
        let name = self
            .name
            .ok_or_else(|| Error::invalid_entity("name is required"))?;
        let now = Timestamp::now();

        if entity_type == EntityType::Custom && self.custom_type.is_none() {
            return Err(Error::invalid_entity(
                "custom_type is required when entity_type is Custom",
            ));
        }

        let entity = Entity {
            id,
            entity_type,
            name,
            description: self.description,
            attributes: self.attributes,
            source_ids: self.source_ids,
            created_at: self.created_at.unwrap_or(now),
            updated_at: self.updated_at.unwrap_or(now),
            schema_version: SchemaVersion::CURRENT,
            custom_type: self.custom_type,
        };

        entity
            .validate()
            .map_err(|e| Error::validation(e.to_string()))?;
        Ok(entity)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intelligence::attribute::AttributeValue;
    use crate::types::identifiers::SourceId;
    use std::str::FromStr;

    #[test]
    fn test_entity_builder() {
        let source_id = SourceId::new();
        let entity = Entity::builder()
            .entity_type(EntityType::Domain)
            .name("example.org")
            .source(source_id)
            .build()
            .unwrap();

        assert_eq!(entity.entity_type(), EntityType::Domain);
        assert_eq!(entity.name(), "example.org");
        assert_eq!(entity.source_ids().len(), 1);
    }

    #[test]
    fn test_entity_builder_missing_type() {
        let result = Entity::builder().name("test").build();
        assert!(result.is_err());
    }

    #[test]
    fn test_entity_builder_missing_name() {
        let result = Entity::builder().entity_type(EntityType::Domain).build();
        assert!(result.is_err());
    }

    #[test]
    fn test_entity_custom_type_required() {
        let result = Entity::builder()
            .entity_type(EntityType::Custom)
            .name("test")
            .build();
        assert!(result.is_err());

        let entity = Entity::builder()
            .entity_type(EntityType::Custom)
            .name("test")
            .custom_type("my_custom_type")
            .build()
            .unwrap();
        assert_eq!(entity.custom_type(), Some("my_custom_type"));
    }

    #[test]
    fn test_entity_attributes() {
        let attr = Attribute::new(
            "registrar",
            AttributeValue::String("Example Registrar".to_string()),
        );
        let entity = Entity::builder()
            .entity_type(EntityType::Domain)
            .name("example.org")
            .attribute(attr.clone())
            .build()
            .unwrap();

        assert!(entity.attributes().contains_key("registrar"));
        assert_eq!(entity.attribute("registrar"), Some(&attr));
    }

    #[test]
    fn test_entity_add_attribute() {
        let mut entity = Entity::builder()
            .entity_type(EntityType::Domain)
            .name("example.org")
            .build()
            .unwrap();

        let attr = Attribute::new(
            "registrar",
            AttributeValue::String("New Registrar".to_string()),
        );
        entity.add_attribute(attr);

        assert!(entity.attributes().contains_key("registrar"));
    }

    #[test]
    fn test_entity_add_source() {
        let mut entity = Entity::builder()
            .entity_type(EntityType::Domain)
            .name("example.org")
            .build()
            .unwrap();

        let source_id = SourceId::new();
        entity.add_source_id(source_id);
        assert_eq!(entity.source_ids().len(), 1);

        // Adding same source again should not duplicate
        entity.add_source_id(source_id);
        assert_eq!(entity.source_ids().len(), 1);
    }

    #[test]
    fn test_entity_serialization() {
        let entity = Entity::builder()
            .entity_type(EntityType::Domain)
            .name("example.org")
            .build()
            .unwrap();

        let json = serde_json::to_string(&entity).unwrap();
        let deserialized: Entity = serde_json::from_str(&json).unwrap();
        assert_eq!(entity, deserialized);
    }

    #[test]
    fn test_entity_type_display() {
        assert_eq!(EntityType::Domain.to_string(), "domain");
        assert_eq!(EntityType::IpAddress.to_string(), "ip_address");
        assert_eq!(EntityType::Custom.to_string(), "custom");
    }

    #[test]
    fn test_entity_type_from_str() {
        assert_eq!(EntityType::from_str("domain").unwrap(), EntityType::Domain);
        assert_eq!(
            EntityType::from_str("ip_address").unwrap(),
            EntityType::IpAddress
        );
        assert_eq!(EntityType::from_str("ip").unwrap(), EntityType::IpAddress);
        assert_eq!(
            EntityType::from_str("org").unwrap(),
            EntityType::Organization
        );
        assert!(EntityType::from_str("unknown").is_err());
    }
}
