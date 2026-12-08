//! Observation data model for Maemstorm intelligence.
//!
//! Observations represent individual pieces of collected information
//! about entities, with provenance and optional confidence assessments.

use crate::error::{Error, Result};
use crate::intelligence::attribute::Attribute;
use crate::provenance::confidence::{Confidence, ConfidenceLevel};
use crate::types::identifiers::{EntityId, ObservationId, SourceId};
use crate::types::timestamps::Timestamp;
use crate::types::version::{SchemaVersion, Versioned};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::fmt;
use validator::Validate;

/// Observation type classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObservationType {
    /// DNS resolution observed.
    DnsResolution,
    /// WHOIS record observed.
    WhoisRecord,
    /// SSL/TLS certificate observed.
    Certificate,
    /// HTTP response observed.
    HttpResponse,
    /// Network scan result observed.
    NetworkScan,
    /// File hash observed.
    FileHash,
    /// Email header observed.
    EmailHeader,
    /// Social media post observed.
    SocialMediaPost,
    /// Document content observed.
    DocumentContent,
    /// Vulnerability scan result.
    VulnerabilityScan,
    /// Malware analysis result.
    MalwareAnalysis,
    /// Threat intelligence report.
    ThreatIntelReport,
    /// Human analysis or assessment.
    HumanAssessment,
    /// Custom/extensible observation type.
    Custom,
}

impl fmt::Display for ObservationType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            ObservationType::DnsResolution => "dns_resolution",
            ObservationType::WhoisRecord => "whois_record",
            ObservationType::Certificate => "certificate",
            ObservationType::HttpResponse => "http_response",
            ObservationType::NetworkScan => "network_scan",
            ObservationType::FileHash => "file_hash",
            ObservationType::EmailHeader => "email_header",
            ObservationType::SocialMediaPost => "social_media_post",
            ObservationType::DocumentContent => "document_content",
            ObservationType::VulnerabilityScan => "vulnerability_scan",
            ObservationType::MalwareAnalysis => "malware_analysis",
            ObservationType::ThreatIntelReport => "threat_intel_report",
            ObservationType::HumanAssessment => "human_assessment",
            ObservationType::Custom => "custom",
        };
        write!(f, "{}", s)
    }
}

impl std::str::FromStr for ObservationType {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "dns_resolution" => Ok(ObservationType::DnsResolution),
            "whois_record" => Ok(ObservationType::WhoisRecord),
            "certificate" => Ok(ObservationType::Certificate),
            "http_response" => Ok(ObservationType::HttpResponse),
            "network_scan" => Ok(ObservationType::NetworkScan),
            "file_hash" => Ok(ObservationType::FileHash),
            "email_header" => Ok(ObservationType::EmailHeader),
            "social_media_post" => Ok(ObservationType::SocialMediaPost),
            "document_content" => Ok(ObservationType::DocumentContent),
            "vulnerability_scan" => Ok(ObservationType::VulnerabilityScan),
            "malware_analysis" => Ok(ObservationType::MalwareAnalysis),
            "threat_intel_report" => Ok(ObservationType::ThreatIntelReport),
            "human_assessment" => Ok(ObservationType::HumanAssessment),
            "custom" => Ok(ObservationType::Custom),
            _ => Err(Error::invalid_observation(format!(
                "unknown observation type: {}",
                s
            ))),
        }
    }
}

/// An observation about an entity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Validate)]
#[serde(rename_all = "snake_case")]
pub struct Observation {
    /// Unique identifier.
    pub id: ObservationId,
    /// Observation type.
    pub observation_type: ObservationType,
    /// Subject entity ID.
    pub subject_entity_id: EntityId,
    /// Observed value (serialized JSON).
    pub observed_value: serde_json::Value,
    /// Optional human-readable description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Observation attributes.
    #[serde(default)]
    pub attributes: IndexMap<String, Attribute>,
    /// Source identifier.
    pub source_id: SourceId,
    /// Collection timestamp.
    pub collected_at: Timestamp,
    /// Optional confidence assessment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confidence: Option<Confidence>,
    /// Schema version.
    #[serde(default = "SchemaVersion::default")]
    pub schema_version: SchemaVersion,
    /// Optional custom type string (for ObservationType::Custom).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_type: Option<String>,
}

impl Observation {
    /// Get a builder for constructing an Observation.
    pub fn builder() -> ObservationBuilder {
        ObservationBuilder::default()
    }

    /// Get the observation's unique identifier.
    pub fn id(&self) -> &ObservationId {
        &self.id
    }

    /// Get the observation type.
    pub fn observation_type(&self) -> ObservationType {
        self.observation_type
    }

    /// Get the subject entity ID.
    pub fn subject_entity_id(&self) -> &EntityId {
        &self.subject_entity_id
    }

    /// Get the observed value.
    pub fn observed_value(&self) -> &serde_json::Value {
        &self.observed_value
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

    /// Get the source ID.
    pub fn source_id(&self) -> &SourceId {
        &self.source_id
    }

    /// Get the collection timestamp.
    pub fn collected_at(&self) -> Timestamp {
        self.collected_at
    }

    /// Get the confidence assessment.
    pub fn confidence(&self) -> Option<&Confidence> {
        self.confidence.as_ref()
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
    }

    /// Set the confidence assessment (mutable).
    pub fn set_confidence(&mut self, confidence: Confidence) {
        self.confidence = Some(confidence);
    }

    /// Check if this observation has a confidence assessment.
    pub fn has_confidence(&self) -> bool {
        self.confidence.is_some()
    }

    /// Get the confidence level, if assessed.
    pub fn confidence_level(&self) -> Option<ConfidenceLevel> {
        self.confidence.as_ref().map(|c| c.level)
    }
}

impl Versioned for Observation {
    fn schema_version(&self) -> SchemaVersion {
        self.schema_version
    }
}

impl fmt::Display for Observation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} on {} [{}]",
            self.observation_type, self.subject_entity_id, self.id
        )
    }
}

/// Builder for constructing Observation instances.
#[derive(Debug, Default, Clone)]
pub struct ObservationBuilder {
    id: Option<ObservationId>,
    observation_type: Option<ObservationType>,
    subject_entity_id: Option<EntityId>,
    observed_value: Option<serde_json::Value>,
    description: Option<String>,
    attributes: IndexMap<String, Attribute>,
    source_id: Option<SourceId>,
    collected_at: Option<Timestamp>,
    confidence: Option<Confidence>,
    custom_type: Option<String>,
}

impl ObservationBuilder {
    /// Set the observation ID (generated if not provided).
    pub fn id(mut self, id: ObservationId) -> Self {
        self.id = Some(id);
        self
    }

    /// Set the observation type (required).
    pub fn observation_type(mut self, observation_type: ObservationType) -> Self {
        self.observation_type = Some(observation_type);
        self
    }

    /// Set the subject entity ID (required).
    pub fn subject_entity_id(mut self, subject_entity_id: EntityId) -> Self {
        self.subject_entity_id = Some(subject_entity_id);
        self
    }

    /// Set the observed value (required). Accepts any type that serializes to JSON.
    pub fn observed_value<T: Serialize>(mut self, value: T) -> Result<Self> {
        self.observed_value = Some(
            serde_json::to_value(value).map_err(|e| Error::invalid_observation(e.to_string()))?,
        );
        Ok(self)
    }

    /// Set the observed value as a raw JSON value.
    pub fn observed_value_raw(mut self, value: serde_json::Value) -> Self {
        self.observed_value = Some(value);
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

    /// Set the source ID (required).
    pub fn source_id(mut self, source_id: SourceId) -> Self {
        self.source_id = Some(source_id);
        self
    }

    /// Set the collection timestamp (defaults to now).
    pub fn collected_at(mut self, collected_at: Timestamp) -> Self {
        self.collected_at = Some(collected_at);
        self
    }

    /// Set the confidence assessment.
    pub fn confidence(mut self, confidence: Confidence) -> Self {
        self.confidence = Some(confidence);
        self
    }

    /// Set the custom type string (for ObservationType::Custom).
    pub fn custom_type(mut self, custom_type: impl Into<String>) -> Self {
        self.custom_type = Some(custom_type.into());
        self
    }

    /// Build the observation.
    pub fn build(self) -> Result<Observation> {
        let id = self.id.unwrap_or_default();
        let observation_type = self
            .observation_type
            .ok_or_else(|| Error::invalid_observation("observation_type is required"))?;
        let subject_entity_id = self
            .subject_entity_id
            .ok_or_else(|| Error::invalid_observation("subject_entity_id is required"))?;
        let observed_value = self
            .observed_value
            .ok_or_else(|| Error::invalid_observation("observed_value is required"))?;
        let source_id = self
            .source_id
            .ok_or_else(|| Error::invalid_observation("source_id is required"))?;
        let now = Timestamp::now();

        if observation_type == ObservationType::Custom && self.custom_type.is_none() {
            return Err(Error::invalid_observation(
                "custom_type is required when observation_type is Custom",
            ));
        }

        let observation = Observation {
            id,
            observation_type,
            subject_entity_id,
            observed_value,
            description: self.description,
            attributes: self.attributes,
            source_id,
            collected_at: self.collected_at.unwrap_or(now),
            confidence: self.confidence,
            schema_version: SchemaVersion::CURRENT,
            custom_type: self.custom_type,
        };

        observation
            .validate()
            .map_err(|e| Error::validation(e.to_string()))?;
        Ok(observation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;
    use crate::provenance::confidence::{Confidence, ConfidenceLevel};
    use crate::types::identifiers::{EntityId, SourceId};

    #[test]
    fn test_observation_builder() {
        let entity_id = EntityId::new();
        let source_id = SourceId::new();

        let observation = Observation::builder()
            .observation_type(ObservationType::DnsResolution)
            .subject_entity_id(entity_id)
            .observed_value(serde_json::json!({"ip": "192.0.2.1"}))
            .unwrap()
            .source_id(source_id)
            .build()
            .unwrap();

        assert_eq!(
            observation.observation_type(),
            ObservationType::DnsResolution
        );
        assert_eq!(observation.subject_entity_id(), &entity_id);
        assert_eq!(observation.source_id(), &source_id);
        assert_eq!(observation.observed_value()["ip"], "192.0.2.1");
    }

    #[test]
    fn test_observation_builder_missing_fields() {
        let entity_id = EntityId::new();
        let source_id = SourceId::new();

        let result = Observation::builder()
            .subject_entity_id(entity_id)
            .observed_value(serde_json::json!({}))
            .unwrap()
            .source_id(source_id)
            .build();
        assert!(result.is_err());

        let result = Observation::builder()
            .observation_type(ObservationType::DnsResolution)
            .observed_value(serde_json::json!({}))
            .unwrap()
            .source_id(source_id)
            .build();
        assert!(result.is_err());

        let result = Observation::builder()
            .observation_type(ObservationType::DnsResolution)
            .subject_entity_id(entity_id)
            .source_id(source_id)
            .build();
        assert!(result.is_err());

        let result = Observation::builder()
            .observation_type(ObservationType::DnsResolution)
            .subject_entity_id(entity_id)
            .observed_value(serde_json::json!({}))
            .unwrap()
            .build();
        assert!(result.is_err());
    }

    #[test]
    fn test_observation_custom_type_required() {
        let entity_id = EntityId::new();
        let source_id = SourceId::new();

        let result = Observation::builder()
            .observation_type(ObservationType::Custom)
            .subject_entity_id(entity_id)
            .observed_value(serde_json::json!({}))
            .unwrap()
            .source_id(source_id)
            .build();
        assert!(result.is_err());

        let observation = Observation::builder()
            .observation_type(ObservationType::Custom)
            .subject_entity_id(entity_id)
            .observed_value(serde_json::json!({}))
            .unwrap()
            .source_id(source_id)
            .custom_type("my_custom_obs")
            .build()
            .unwrap();
        assert_eq!(observation.custom_type(), Some("my_custom_obs"));
    }

    #[test]
    fn test_observation_confidence() {
        let entity_id = EntityId::new();
        let source_id = SourceId::new();
        let confidence = Confidence::builder()
            .level(ConfidenceLevel::High)
            .score(0.9)
            .build()
            .unwrap();

        let observation = Observation::builder()
            .observation_type(ObservationType::DnsResolution)
            .subject_entity_id(entity_id)
            .observed_value(serde_json::json!({"ip": "192.0.2.1"}))
            .unwrap()
            .source_id(source_id)
            .confidence(confidence)
            .build()
            .unwrap();

        assert!(observation.has_confidence());
        assert_eq!(observation.confidence_level(), Some(ConfidenceLevel::High));
    }

    #[test]
    fn test_observation_attributes() {
        let attr = Attribute::new("resolver", "8.8.8.8");
        let observation = Observation::builder()
            .observation_type(ObservationType::DnsResolution)
            .subject_entity_id(EntityId::new())
            .observed_value(serde_json::json!({"ip": "192.0.2.1"}))
            .unwrap()
            .source_id(SourceId::new())
            .attribute(attr.clone())
            .build()
            .unwrap();

        assert!(observation.attributes().contains_key("resolver"));
    }

    #[test]
    fn test_observation_serialization() {
        let observation = Observation::builder()
            .observation_type(ObservationType::DnsResolution)
            .subject_entity_id(EntityId::new())
            .observed_value(serde_json::json!({"ip": "192.0.2.1"}))
            .unwrap()
            .source_id(SourceId::new())
            .build()
            .unwrap();

        let json = serde_json::to_string(&observation).unwrap();
        let deserialized: Observation = serde_json::from_str(&json).unwrap();
        assert_eq!(observation, deserialized);
    }

    #[test]
    fn test_observation_type_display() {
        assert_eq!(ObservationType::DnsResolution.to_string(), "dns_resolution");
        assert_eq!(ObservationType::Custom.to_string(), "custom");
    }

    #[test]
    fn test_observation_type_from_str() {
        assert_eq!(
            ObservationType::from_str("dns_resolution").unwrap(),
            ObservationType::DnsResolution
        );
        assert_eq!(
            ObservationType::from_str("whois_record").unwrap(),
            ObservationType::WhoisRecord
        );
        assert!(ObservationType::from_str("unknown").is_err());
    }
}
