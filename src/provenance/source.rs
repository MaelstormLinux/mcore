//! Source data model for Maemstorm provenance.
//!
//! Sources represent the origin of information, including URLs, documents,
//! human analysts, tools, and other data providers.

use crate::error::{Error, Result};
use crate::intelligence::attribute::{Attribute, AttributeValue};
use crate::types::identifiers::{SourceId, SourceId as SourceIdType};
use crate::types::timestamps::Timestamp;
use crate::types::version::{SchemaVersion, Versioned};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::fmt;
use url::Url;
use validator::Validate;

/// Source type classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceType {
    /// Web page or online resource.
    Web,
    /// Document file (PDF, Word, etc.).
    Document,
    /// Human analyst or researcher.
    Human,
    /// Automated tool or scanner.
    Tool,
    /// API service or feed.
    Api,
    /// Database or dataset.
    Database,
    /// Email message.
    Email,
    /// Social media post.
    SocialMedia,
    /// Network capture (PCAP, etc.).
    NetworkCapture,
    /// File system artifact.
    FileSystem,
    /// Memory dump or forensic image.
    MemoryDump,
    /// Custom/extensible source type.
    Custom,
}

impl fmt::Display for SourceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            SourceType::Web => "web",
            SourceType::Document => "document",
            SourceType::Human => "human",
            SourceType::Tool => "tool",
            SourceType::Api => "api",
            SourceType::Database => "database",
            SourceType::Email => "email",
            SourceType::SocialMedia => "social_media",
            SourceType::NetworkCapture => "network_capture",
            SourceType::FileSystem => "file_system",
            SourceType::MemoryDump => "memory_dump",
            SourceType::Custom => "custom",
        };
        write!(f, "{}", s)
    }
}

impl std::str::FromStr for SourceType {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "web" => Ok(SourceType::Web),
            "document" => Ok(SourceType::Document),
            "human" => Ok(SourceType::Human),
            "tool" => Ok(SourceType::Tool),
            "api" => Ok(SourceType::Api),
            "database" => Ok(SourceType::Database),
            "email" => Ok(SourceType::Email),
            "social_media" => Ok(SourceType::SocialMedia),
            "network_capture" => Ok(SourceType::NetworkCapture),
            "file_system" => Ok(SourceType::FileSystem),
            "memory_dump" => Ok(SourceType::MemoryDump),
            "custom" => Ok(SourceType::Custom),
            _ => Err(Error::invalid_source(format!("unknown source type: {}", s))),
        }
    }
}

/// Reliability assessment for a source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceReliability {
    /// Source is highly reliable (e.g., official government publications).
    High,
    /// Source is generally reliable but may have occasional errors.
    Medium,
    /// Source reliability is unknown or mixed.
    Unknown,
    /// Source is known to be unreliable or biased.
    Low,
}

impl fmt::Display for SourceReliability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            SourceReliability::High => "high",
            SourceReliability::Medium => "medium",
            SourceReliability::Unknown => "unknown",
            SourceReliability::Low => "low",
        };
        write!(f, "{}", s)
    }
}

/// A source of information.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Validate)]
#[serde(rename_all = "snake_case")]
pub struct Source {
    /// Unique identifier.
    pub id: SourceId,
    /// Source type.
    pub source_type: SourceType,
    /// Human-readable name.
    pub name: String,
    /// Optional description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Original URL if applicable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<Url>,
    /// Source reliability assessment.
    #[serde(default = "default_reliability")]
    pub reliability: SourceReliability,
    /// Source attributes (metadata).
    #[serde(default)]
    pub attributes: IndexMap<String, Attribute>,
    /// Creation timestamp.
    pub created_at: Timestamp,
    /// Last modification timestamp.
    pub updated_at: Timestamp,
    /// Schema version.
    #[serde(default = "SchemaVersion::default")]
    pub schema_version: SchemaVersion,
    /// Optional custom type string (for SourceType::Custom).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_type: Option<String>,
}

fn default_reliability() -> SourceReliability {
    SourceReliability::Unknown
}

impl Source {
    /// Get a builder for constructing a Source.
    pub fn builder() -> SourceBuilder {
        SourceBuilder::default()
    }

    /// Create a new source with minimal required fields.
    pub fn new(url: impl Into<String>) -> Result<Self> {
        let url_str: String = url.into();
        let parsed_url = Url::parse(&url_str)?;
        Self::builder()
            .source_type(SourceType::Web)
            .name(url_str.clone())
            .url(parsed_url)
            .build()
    }

    /// Get the source's unique identifier.
    pub fn id(&self) -> &SourceId {
        &self.id
    }

    /// Get the source type.
    pub fn source_type(&self) -> SourceType {
        self.source_type
    }

    /// Get the source name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Get the description.
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// Get the URL.
    pub fn url(&self) -> Option<&Url> {
        self.url.as_ref()
    }

    /// Get the reliability.
    pub fn reliability(&self) -> SourceReliability {
        self.reliability
    }

    /// Get the attributes.
    pub fn attributes(&self) -> &IndexMap<String, Attribute> {
        &self.attributes
    }

    /// Get a specific attribute by key.
    pub fn attribute(&self, key: &str) -> Option<&Attribute> {
        self.attributes.get(key)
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

    /// Set the reliability (mutable).
    pub fn set_reliability(&mut self, reliability: SourceReliability) {
        self.reliability = reliability;
        self.updated_at = Timestamp::now();
    }

    /// Set the description (mutable).
    pub fn set_description(&mut self, description: Option<String>) {
        self.description = description;
        self.updated_at = Timestamp::now();
    }
}

impl Versioned for Source {
    fn schema_version(&self) -> SchemaVersion {
        self.schema_version
    }
}

impl fmt::Display for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({}) [{}]", self.name, self.source_type, self.id)
    }
}

/// Builder for constructing Source instances.
#[derive(Debug, Default, Clone)]
pub struct SourceBuilder {
    id: Option<SourceId>,
    source_type: Option<SourceType>,
    name: Option<String>,
    description: Option<String>,
    url: Option<Url>,
    reliability: Option<SourceReliability>,
    attributes: IndexMap<String, Attribute>,
    created_at: Option<Timestamp>,
    updated_at: Option<Timestamp>,
    custom_type: Option<String>,
}

impl SourceBuilder {
    /// Set the source ID (generated if not provided).
    pub fn id(mut self, id: SourceId) -> Self {
        self.id = Some(id);
        self
    }

    /// Set the source type (required).
    pub fn source_type(mut self, source_type: SourceType) -> Self {
        self.source_type = Some(source_type);
        self
    }

    /// Set the source name (required).
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Set the description.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Set the URL.
    pub fn url(mut self, url: Url) -> Self {
        self.url = Some(url);
        self
    }

    /// Set the URL from a string.
    pub fn url_str(mut self, url: impl Into<String>) -> Result<Self> {
        self.url = Some(Url::parse(&url.into())?);
        Ok(self)
    }

    /// Set the reliability.
    pub fn reliability(mut self, reliability: SourceReliability) -> Self {
        self.reliability = Some(reliability);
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

    /// Set the custom type string (for SourceType::Custom).
    pub fn custom_type(mut self, custom_type: impl Into<String>) -> Self {
        self.custom_type = Some(custom_type.into());
        self
    }

    /// Build the source.
    pub fn build(self) -> Result<Source> {
        let id = self.id.unwrap_or_default();
        let source_type = self
            .source_type
            .ok_or_else(|| Error::invalid_source("source_type is required"))?;
        let name = self
            .name
            .ok_or_else(|| Error::invalid_source("name is required"))?;
        let now = Timestamp::now();

        if source_type == SourceType::Custom && self.custom_type.is_none() {
            return Err(Error::invalid_source(
                "custom_type is required when source_type is Custom",
            ));
        }

        let source = Source {
            id,
            source_type,
            name,
            description: self.description,
            url: self.url,
            reliability: self.reliability.unwrap_or(SourceReliability::Unknown),
            attributes: self.attributes,
            created_at: self.created_at.unwrap_or(now),
            updated_at: self.updated_at.unwrap_or(now),
            schema_version: SchemaVersion::CURRENT,
            custom_type: self.custom_type,
        };

        source
            .validate()
            .map_err(|e| Error::validation(e.to_string()))?;
        Ok(source)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::identifiers::SourceId;

    #[test]
    fn test_source_builder() {
        let source = Source::builder()
            .source_type(SourceType::Web)
            .name("Example Site")
            .url_str("https://example.org")
            .unwrap()
            .reliability(SourceReliability::High)
            .build()
            .unwrap();

        assert_eq!(source.source_type(), SourceType::Web);
        assert_eq!(source.name(), "Example Site");
        assert_eq!(source.url().unwrap().as_str(), "https://example.org/");
        assert_eq!(source.reliability(), SourceReliability::High);
    }

    #[test]
    fn test_source_new() {
        let source = Source::new("https://example.org").unwrap();
        assert_eq!(source.source_type(), SourceType::Web);
        assert_eq!(source.url().unwrap().as_str(), "https://example.org/");
    }

    #[test]
    fn test_source_new_invalid_url() {
        let result = Source::new("not-a-url");
        assert!(result.is_err());
    }

    #[test]
    fn test_source_builder_missing_fields() {
        let result = Source::builder().name("Test").build();
        assert!(result.is_err());

        let result = Source::builder().source_type(SourceType::Web).build();
        assert!(result.is_err());
    }

    #[test]
    fn test_source_custom_type_required() {
        let result = Source::builder()
            .source_type(SourceType::Custom)
            .name("Test")
            .build();
        assert!(result.is_err());

        let source = Source::builder()
            .source_type(SourceType::Custom)
            .name("Test")
            .custom_type("my_custom_source")
            .build()
            .unwrap();
        assert_eq!(source.custom_type(), Some("my_custom_source"));
    }

    #[test]
    fn test_source_attributes() {
        let attr = Attribute::new("author", AttributeValue::String("John Doe".to_string()));
        let source = Source::builder()
            .source_type(SourceType::Document)
            .name("Report.pdf")
            .attribute(attr.clone())
            .build()
            .unwrap();

        assert!(source.attributes().contains_key("author"));
    }

    #[test]
    fn test_source_reliability() {
        let source = Source::builder()
            .source_type(SourceType::Web)
            .name("Test")
            .reliability(SourceReliability::High)
            .build()
            .unwrap();
        assert_eq!(source.reliability(), SourceReliability::High);

        // Default should be Unknown
        let source = Source::builder()
            .source_type(SourceType::Web)
            .name("Test")
            .build()
            .unwrap();
        assert_eq!(source.reliability(), SourceReliability::Unknown);
    }

    #[test]
    fn test_source_serialization() {
        let source = Source::builder()
            .source_type(SourceType::Web)
            .name("Example")
            .url_str("https://example.org")
            .unwrap()
            .build()
            .unwrap();

        let json = serde_json::to_string(&source).unwrap();
        let deserialized: Source = serde_json::from_str(&json).unwrap();
        assert_eq!(source, deserialized);
    }

    #[test]
    fn test_source_type_display() {
        assert_eq!(SourceType::Web.to_string(), "web");
        assert_eq!(SourceType::Custom.to_string(), "custom");
    }

    #[test]
    fn test_source_type_from_str() {
        assert_eq!(SourceType::from_str("web").unwrap(), SourceType::Web);
        assert_eq!(
            SourceType::from_str("document").unwrap(),
            SourceType::Document
        );
        assert!(SourceType::from_str("unknown").is_err());
    }

    #[test]
    fn test_source_reliability_display() {
        assert_eq!(SourceReliability::High.to_string(), "high");
        assert_eq!(SourceReliability::Unknown.to_string(), "unknown");
    }
}
