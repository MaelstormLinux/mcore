//! Relationship data model for Maemstorm intelligence.
//!
//! Relationships represent connections between entities in the intelligence graph.

use crate::error::{Error, Result};
use crate::intelligence::attribute::{Attribute, AttributeValue};
use crate::types::identifiers::{EntityId, RelationshipId, SourceId};
use crate::types::timestamps::Timestamp;
use crate::types::version::{SchemaVersion, Versioned};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::fmt;
use validator::Validate;

/// Relationship type classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelationshipType {
    /// Domain resolves to IP address.
    ResolvesTo,
    /// Domain is subdomain of another domain.
    SubdomainOf,
    /// IP belongs to ASN.
    BelongsToAsn,
    /// Email sent from domain.
    SentFromDomain,
    /// Email sent from IP.
    SentFromIp,
    /// Person works for organization.
    WorksFor,
    /// Person member of organization.
    MemberOf,
    /// Organization located at location.
    LocatedAt,
    /// Infrastructure hosts domain.
    Hosts,
    /// Infrastructure runs service.
    RunsService,
    /// Certificate issued for domain.
    IssuedFor,
    /// Certificate issued by CA.
    IssuedBy,
    /// Vulnerability affects software.
    Affects,
    /// Malware communicates with infrastructure.
    CommunicatesWith,
    /// Threat actor uses infrastructure.
    UsesInfrastructure,
    /// Threat actor conducts campaign.
    ConductsCampaign,
    /// Campaign targets entity.
    Targets,
    /// Entity related to another entity.
    RelatedTo,
    /// Custom/extensible relationship type.
    Custom,
}

impl fmt::Display for RelationshipType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            RelationshipType::ResolvesTo => "resolves_to",
            RelationshipType::SubdomainOf => "subdomain_of",
            RelationshipType::BelongsToAsn => "belongs_to_asn",
            RelationshipType::SentFromDomain => "sent_from_domain",
            RelationshipType::SentFromIp => "sent_from_ip",
            RelationshipType::WorksFor => "works_for",
            RelationshipType::MemberOf => "member_of",
            RelationshipType::LocatedAt => "located_at",
            RelationshipType::Hosts => "hosts",
            RelationshipType::RunsService => "runs_service",
            RelationshipType::IssuedFor => "issued_for",
            RelationshipType::IssuedBy => "issued_by",
            RelationshipType::Affects => "affects",
            RelationshipType::CommunicatesWith => "communicates_with",
            RelationshipType::UsesInfrastructure => "uses_infrastructure",
            RelationshipType::ConductsCampaign => "conducts_campaign",
            RelationshipType::Targets => "targets",
            RelationshipType::RelatedTo => "related_to",
            RelationshipType::Custom => "custom",
        };
        write!(f, "{}", s)
    }
}

impl std::str::FromStr for RelationshipType {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "resolves_to" => Ok(RelationshipType::ResolvesTo),
            "subdomain_of" => Ok(RelationshipType::SubdomainOf),
            "belongs_to_asn" => Ok(RelationshipType::BelongsToAsn),
            "sent_from_domain" => Ok(RelationshipType::SentFromDomain),
            "sent_from_ip" => Ok(RelationshipType::SentFromIp),
            "works_for" => Ok(RelationshipType::WorksFor),
            "member_of" => Ok(RelationshipType::MemberOf),
            "located_at" => Ok(RelationshipType::LocatedAt),
            "hosts" => Ok(RelationshipType::Hosts),
            "runs_service" => Ok(RelationshipType::RunsService),
            "issued_for" => Ok(RelationshipType::IssuedFor),
            "issued_by" => Ok(RelationshipType::IssuedBy),
            "affects" => Ok(RelationshipType::Affects),
            "communicates_with" => Ok(RelationshipType::CommunicatesWith),
            "uses_infrastructure" => Ok(RelationshipType::UsesInfrastructure),
            "conducts_campaign" => Ok(RelationshipType::ConductsCampaign),
            "targets" => Ok(RelationshipType::Targets),
            "related_to" => Ok(RelationshipType::RelatedTo),
            "custom" => Ok(RelationshipType::Custom),
            _ => Err(Error::invalid_relationship(format!(
                "unknown relationship type: {}",
                s
            ))),
        }
    }
}

/// A relationship between two entities.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Validate)]
#[serde(rename_all = "snake_case")]
pub struct Relationship {
    /// Unique identifier.
    pub id: RelationshipId,
    /// Relationship type.
    pub relationship_type: RelationshipType,
    /// Source entity ID.
    pub source_entity_id: EntityId,
    /// Target entity ID.
    pub target_entity_id: EntityId,
    /// Optional description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Relationship attributes.
    #[serde(default)]
    pub attributes: IndexMap<String, Attribute>,
    /// Supporting observation IDs.
    #[serde(default)]
    pub observation_ids: Vec<crate::types::identifiers::ObservationId>,
    /// Source identifiers.
    #[serde(default)]
    pub source_ids: Vec<SourceId>,
    /// Creation timestamp.
    pub created_at: Timestamp,
    /// Last modification timestamp.
    pub updated_at: Timestamp,
    /// Schema version.
    #[serde(default = "SchemaVersion::default")]
    pub schema_version: SchemaVersion,
    /// Optional custom type string (for RelationshipType::Custom).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_type: Option<String>,
}

impl Relationship {
    /// Get a builder for constructing a Relationship.
    pub fn builder() -> RelationshipBuilder {
        RelationshipBuilder::default()
    }

    /// Get the relationship's unique identifier.
    pub fn id(&self) -> &RelationshipId {
        &self.id
    }

    /// Get the relationship type.
    pub fn relationship_type(&self) -> RelationshipType {
        self.relationship_type
    }

    /// Get the source entity ID.
    pub fn source_entity_id(&self) -> &EntityId {
        &self.source_entity_id
    }

    /// Get the target entity ID.
    pub fn target_entity_id(&self) -> &EntityId {
        &self.target_entity_id
    }

    /// Get the description.
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// Get the attributes.
    pub fn attributes(&self) -> &IndexMap<String, Attribute> {
        &self.attributes
    }

    /// Get a specific attribute by key.
    pub fn attribute(&self, key: &str) -> Option<&Attribute> {
        self.attributes.get(key)
    }

    /// Get the observation IDs.
    pub fn observation_ids(&self) -> &[crate::types::identifiers::ObservationId] {
        &self.observation_ids
    }

    /// Get the source IDs.
    pub fn source_ids(&self) -> &[SourceId] {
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

    /// Add an attribute (mutable).
    pub fn add_attribute(&mut self, attribute: Attribute) {
        self.attributes.insert(attribute.key.clone(), attribute);
        self.updated_at = Timestamp::now();
    }

    /// Add an observation ID (mutable).
    pub fn add_observation_id(&mut self, observation_id: crate::types::identifiers::ObservationId) {
        if !self.observation_ids.contains(&observation_id) {
            self.observation_ids.push(observation_id);
            self.updated_at = Timestamp::now();
        }
    }

    /// Add a source ID (mutable).
    pub fn add_source_id(&mut self, source_id: SourceId) {
        if !self.source_ids.contains(&source_id) {
            self.source_ids.push(source_id);
            self.updated_at = Timestamp::now();
        }
    }

    /// Check if this is a bidirectional relationship type.
    pub fn is_bidirectional(&self) -> bool {
        matches!(
            self.relationship_type,
            RelationshipType::RelatedTo | RelationshipType::Custom
        )
    }

    /// Get the reverse relationship type, if applicable.
    pub fn reverse_type(&self) -> Option<RelationshipType> {
        match self.relationship_type {
            RelationshipType::ResolvesTo => Some(RelationshipType::ResolvesTo),
            RelationshipType::SubdomainOf => None,
            RelationshipType::BelongsToAsn => None,
            RelationshipType::SentFromDomain => None,
            RelationshipType::SentFromIp => None,
            RelationshipType::WorksFor => None,
            RelationshipType::MemberOf => None,
            RelationshipType::LocatedAt => None,
            RelationshipType::Hosts => None,
            RelationshipType::RunsService => None,
            RelationshipType::IssuedFor => Some(RelationshipType::IssuedBy),
            RelationshipType::IssuedBy => Some(RelationshipType::IssuedFor),
            RelationshipType::Affects => None,
            RelationshipType::CommunicatesWith => Some(RelationshipType::CommunicatesWith),
            RelationshipType::UsesInfrastructure => None,
            RelationshipType::ConductsCampaign => None,
            RelationshipType::Targets => None,
            RelationshipType::RelatedTo => Some(RelationshipType::RelatedTo),
            RelationshipType::Custom => None,
        }
    }
}

impl Versioned for Relationship {
    fn schema_version(&self) -> SchemaVersion {
        self.schema_version
    }
}

impl fmt::Display for Relationship {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} --{}--> {} [{}]",
            self.source_entity_id, self.relationship_type, self.target_entity_id, self.id
        )
    }
}

/// Builder for constructing Relationship instances.
#[derive(Debug, Default, Clone)]
pub struct RelationshipBuilder {
    id: Option<RelationshipId>,
    relationship_type: Option<RelationshipType>,
    source_entity_id: Option<EntityId>,
    target_entity_id: Option<EntityId>,
    description: Option<String>,
    attributes: IndexMap<String, Attribute>,
    observation_ids: Vec<crate::types::identifiers::ObservationId>,
    source_ids: Vec<SourceId>,
    created_at: Option<Timestamp>,
    updated_at: Option<Timestamp>,
    custom_type: Option<String>,
}

impl RelationshipBuilder {
    /// Set the relationship ID (generated if not provided).
    pub fn id(mut self, id: RelationshipId) -> Self {
        self.id = Some(id);
        self
    }

    /// Set the relationship type (required).
    pub fn relationship_type(mut self, relationship_type: RelationshipType) -> Self {
        self.relationship_type = Some(relationship_type);
        self
    }

    /// Set the source entity ID (required).
    pub fn source_entity_id(mut self, source_entity_id: EntityId) -> Self {
        self.source_entity_id = Some(source_entity_id);
        self
    }

    /// Set the target entity ID (required).
    pub fn target_entity_id(mut self, target_entity_id: EntityId) -> Self {
        self.target_entity_id = Some(target_entity_id);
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

    /// Add an observation ID.
    pub fn observation(mut self, observation_id: crate::types::identifiers::ObservationId) -> Self {
        self.observation_ids.push(observation_id);
        self
    }

    /// Add multiple observation IDs.
    pub fn observations(
        mut self,
        observation_ids: impl IntoIterator<Item = crate::types::identifiers::ObservationId>,
    ) -> Self {
        self.observation_ids.extend(observation_ids);
        self
    }

    /// Add a source ID.
    pub fn source(mut self, source_id: SourceId) -> Self {
        self.source_ids.push(source_id);
        self
    }

    /// Add multiple source IDs.
    pub fn sources(mut self, source_ids: impl IntoIterator<Item = SourceId>) -> Self {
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

    /// Set the custom type string (for RelationshipType::Custom).
    pub fn custom_type(mut self, custom_type: impl Into<String>) -> Self {
        self.custom_type = Some(custom_type.into());
        self
    }

    /// Build the relationship.
    pub fn build(self) -> Result<Relationship> {
        let id = self.id.unwrap_or_default();
        let relationship_type = self
            .relationship_type
            .ok_or_else(|| Error::invalid_relationship("relationship_type is required"))?;
        let source_entity_id = self
            .source_entity_id
            .ok_or_else(|| Error::invalid_relationship("source_entity_id is required"))?;
        let target_entity_id = self
            .target_entity_id
            .ok_or_else(|| Error::invalid_relationship("target_entity_id is required"))?;
        let now = Timestamp::now();

        if relationship_type == RelationshipType::Custom && self.custom_type.is_none() {
            return Err(Error::invalid_relationship(
                "custom_type is required when relationship_type is Custom",
            ));
        }

        if source_entity_id == target_entity_id {
            return Err(Error::invalid_relationship(
                "source and target entity IDs cannot be the same",
            ));
        }

        let relationship = Relationship {
            id,
            relationship_type,
            source_entity_id,
            target_entity_id,
            description: self.description,
            attributes: self.attributes,
            observation_ids: self.observation_ids,
            source_ids: self.source_ids,
            created_at: self.created_at.unwrap_or(now),
            updated_at: self.updated_at.unwrap_or(now),
            schema_version: SchemaVersion::CURRENT,
            custom_type: self.custom_type,
        };

        relationship
            .validate()
            .map_err(|e| Error::validation(e.to_string()))?;
        Ok(relationship)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::identifiers::{EntityId, ObservationId, SourceId};

    #[test]
    fn test_relationship_builder() {
        let source_entity = EntityId::new();
        let target_entity = EntityId::new();
        let source_id = SourceId::new();

        let relationship = Relationship::builder()
            .relationship_type(RelationshipType::ResolvesTo)
            .source_entity_id(source_entity)
            .target_entity_id(target_entity)
            .source(source_id)
            .build()
            .unwrap();

        assert_eq!(
            relationship.relationship_type(),
            RelationshipType::ResolvesTo
        );
        assert_eq!(relationship.source_entity_id(), &source_entity);
        assert_eq!(relationship.target_entity_id(), &target_entity);
        assert_eq!(relationship.source_ids().len(), 1);
    }

    #[test]
    fn test_relationship_builder_missing_fields() {
        let source_entity = EntityId::new();
        let target_entity = EntityId::new();

        let result = Relationship::builder()
            .source_entity_id(source_entity)
            .target_entity_id(target_entity)
            .build();
        assert!(result.is_err());

        let result = Relationship::builder()
            .relationship_type(RelationshipType::ResolvesTo)
            .target_entity_id(target_entity)
            .build();
        assert!(result.is_err());

        let result = Relationship::builder()
            .relationship_type(RelationshipType::ResolvesTo)
            .source_entity_id(source_entity)
            .build();
        assert!(result.is_err());
    }

    #[test]
    fn test_relationship_same_source_target() {
        let entity = EntityId::new();
        let result = Relationship::builder()
            .relationship_type(RelationshipType::ResolvesTo)
            .source_entity_id(entity)
            .target_entity_id(entity)
            .build();
        assert!(result.is_err());
    }

    #[test]
    fn test_relationship_custom_type_required() {
        let source_entity = EntityId::new();
        let target_entity = EntityId::new();

        let result = Relationship::builder()
            .relationship_type(RelationshipType::Custom)
            .source_entity_id(source_entity)
            .target_entity_id(target_entity)
            .build();
        assert!(result.is_err());

        let relationship = Relationship::builder()
            .relationship_type(RelationshipType::Custom)
            .source_entity_id(source_entity)
            .target_entity_id(target_entity)
            .custom_type("my_custom_rel")
            .build()
            .unwrap();
        assert_eq!(relationship.custom_type(), Some("my_custom_rel"));
    }

    #[test]
    fn test_relationship_attributes() {
        let attr = Attribute::new("port", AttributeValue::Integer(443));
        let relationship = Relationship::builder()
            .relationship_type(RelationshipType::ResolvesTo)
            .source_entity_id(EntityId::new())
            .target_entity_id(EntityId::new())
            .attribute(attr.clone())
            .build()
            .unwrap();

        assert!(relationship.attributes().contains_key("port"));
    }

    #[test]
    fn test_relationship_observations() {
        let obs_id = ObservationId::new();
        let relationship = Relationship::builder()
            .relationship_type(RelationshipType::ResolvesTo)
            .source_entity_id(EntityId::new())
            .target_entity_id(EntityId::new())
            .observation(obs_id)
            .build()
            .unwrap();

        assert_eq!(relationship.observation_ids().len(), 1);
    }

    #[test]
    fn test_relationship_reverse_type() {
        let rel = Relationship::builder()
            .relationship_type(RelationshipType::IssuedFor)
            .source_entity_id(EntityId::new())
            .target_entity_id(EntityId::new())
            .build()
            .unwrap();
        assert_eq!(rel.reverse_type(), Some(RelationshipType::IssuedBy));

        let rel = Relationship::builder()
            .relationship_type(RelationshipType::CommunicatesWith)
            .source_entity_id(EntityId::new())
            .target_entity_id(EntityId::new())
            .build()
            .unwrap();
        assert_eq!(rel.reverse_type(), Some(RelationshipType::CommunicatesWith));

        let rel = Relationship::builder()
            .relationship_type(RelationshipType::ResolvesTo)
            .source_entity_id(EntityId::new())
            .target_entity_id(EntityId::new())
            .build()
            .unwrap();
        assert_eq!(rel.reverse_type(), Some(RelationshipType::ResolvesTo));

        let rel = Relationship::builder()
            .relationship_type(RelationshipType::SubdomainOf)
            .source_entity_id(EntityId::new())
            .target_entity_id(EntityId::new())
            .build()
            .unwrap();
        assert_eq!(rel.reverse_type(), None);
    }

    #[test]
    fn test_relationship_is_bidirectional() {
        let rel = Relationship::builder()
            .relationship_type(RelationshipType::RelatedTo)
            .source_entity_id(EntityId::new())
            .target_entity_id(EntityId::new())
            .build()
            .unwrap();
        assert!(rel.is_bidirectional());

        let rel = Relationship::builder()
            .relationship_type(RelationshipType::ResolvesTo)
            .source_entity_id(EntityId::new())
            .target_entity_id(EntityId::new())
            .build()
            .unwrap();
        assert!(!rel.is_bidirectional());
    }

    #[test]
    fn test_relationship_serialization() {
        let relationship = Relationship::builder()
            .relationship_type(RelationshipType::ResolvesTo)
            .source_entity_id(EntityId::new())
            .target_entity_id(EntityId::new())
            .build()
            .unwrap();

        let json = serde_json::to_string(&relationship).unwrap();
        let deserialized: Relationship = serde_json::from_str(&json).unwrap();
        assert_eq!(relationship, deserialized);
    }

    #[test]
    fn test_relationship_type_display() {
        assert_eq!(RelationshipType::ResolvesTo.to_string(), "resolves_to");
        assert_eq!(RelationshipType::Custom.to_string(), "custom");
    }

    #[test]
    fn test_relationship_type_from_str() {
        assert_eq!(
            RelationshipType::from_str("resolves_to").unwrap(),
            RelationshipType::ResolvesTo
        );
        assert_eq!(
            RelationshipType::from_str("works_for").unwrap(),
            RelationshipType::WorksFor
        );
        assert!(RelationshipType::from_str("unknown").is_err());
    }
}
