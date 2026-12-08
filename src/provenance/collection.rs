//! Collection metadata for Maemstorm provenance.
//!
//! Tracks how information was collected, including method, timestamps,
//! and tool metadata.

use crate::error::{Error, Result};
use crate::intelligence::attribute::{Attribute, AttributeValue};
use crate::types::identifiers::{CollectionId, SourceId};
use crate::types::timestamps::Timestamp;
use crate::types::version::{SchemaVersion, Versioned};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::fmt;
use validator::Validate;

/// Collection method classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CollectionMethod {
    /// Manual human collection.
    Manual,
    /// Automated API query.
    ApiQuery,
    /// Web scraping/crawling.
    WebScraping,
    /// DNS query.
    DnsQuery,
    /// WHOIS query.
    WhoisQuery,
    /// Network scan (port scan, etc.).
    NetworkScan,
    /// Passive DNS monitoring.
    PassiveDns,
    /// Certificate transparency logs.
    CertificateTransparency,
    /// File hash computation.
    FileHash,
    /// Email parsing.
    EmailParsing,
    /// Social media API.
    SocialMediaApi,
    /// Threat intelligence feed.
    ThreatIntelFeed,
    /// Document parsing/OCR.
    DocumentParsing,
    /// Memory forensics.
    MemoryForensics,
    /// Disk forensics.
    DiskForensics,
    /// Network traffic capture.
    NetworkCapture,
    /// Custom/extensible method.
    Custom,
}

impl fmt::Display for CollectionMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            CollectionMethod::Manual => "manual",
            CollectionMethod::ApiQuery => "api_query",
            CollectionMethod::WebScraping => "web_scraping",
            CollectionMethod::DnsQuery => "dns_query",
            CollectionMethod::WhoisQuery => "whois_query",
            CollectionMethod::NetworkScan => "network_scan",
            CollectionMethod::PassiveDns => "passive_dns",
            CollectionMethod::CertificateTransparency => "certificate_transparency",
            CollectionMethod::FileHash => "file_hash",
            CollectionMethod::EmailParsing => "email_parsing",
            CollectionMethod::SocialMediaApi => "social_media_api",
            CollectionMethod::ThreatIntelFeed => "threat_intel_feed",
            CollectionMethod::DocumentParsing => "document_parsing",
            CollectionMethod::MemoryForensics => "memory_forensics",
            CollectionMethod::DiskForensics => "disk_forensics",
            CollectionMethod::NetworkCapture => "network_capture",
            CollectionMethod::Custom => "custom",
        };
        write!(f, "{}", s)
    }
}

impl std::str::FromStr for CollectionMethod {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "manual" => Ok(CollectionMethod::Manual),
            "api_query" => Ok(CollectionMethod::ApiQuery),
            "web_scraping" => Ok(CollectionMethod::WebScraping),
            "dns_query" => Ok(CollectionMethod::DnsQuery),
            "whois_query" => Ok(CollectionMethod::WhoisQuery),
            "network_scan" => Ok(CollectionMethod::NetworkScan),
            "passive_dns" => Ok(CollectionMethod::PassiveDns),
            "certificate_transparency" => Ok(CollectionMethod::CertificateTransparency),
            "file_hash" => Ok(CollectionMethod::FileHash),
            "email_parsing" => Ok(CollectionMethod::EmailParsing),
            "social_media_api" => Ok(CollectionMethod::SocialMediaApi),
            "threat_intel_feed" => Ok(CollectionMethod::ThreatIntelFeed),
            "document_parsing" => Ok(CollectionMethod::DocumentParsing),
            "memory_forensics" => Ok(CollectionMethod::MemoryForensics),
            "disk_forensics" => Ok(CollectionMethod::DiskForensics),
            "network_capture" => Ok(CollectionMethod::NetworkCapture),
            "custom" => Ok(CollectionMethod::Custom),
            _ => Err(Error::invalid_collection(format!(
                "unknown collection method: {}",
                s
            ))),
        }
    }
}

/// A collection event recording how information was gathered.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Validate)]
#[serde(rename_all = "snake_case")]
pub struct Collection {
    /// Unique identifier.
    pub id: CollectionId,
    /// Collection method.
    pub method: CollectionMethod,
    /// Source that was collected from.
    pub source_id: SourceId,
    /// Tool or agent that performed collection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collector: Option<String>,
    /// Tool version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collector_version: Option<String>,
    /// Collection timestamp.
    pub collected_at: Timestamp,
    /// Collection duration in milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    /// Collection parameters (method-specific).
    #[serde(default)]
    pub parameters: IndexMap<String, AttributeValue>,
    /// Success status.
    #[serde(default = "default_true")]
    pub success: bool,
    /// Error message if failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Additional attributes.
    #[serde(default)]
    pub attributes: IndexMap<String, Attribute>,
    /// Schema version.
    #[serde(default = "SchemaVersion::default")]
    pub schema_version: SchemaVersion,
    /// Optional custom type string (for CollectionMethod::Custom).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_type: Option<String>,
}

fn default_true() -> bool {
    true
}

impl Collection {
    /// Get a builder for constructing a Collection.
    pub fn builder() -> CollectionBuilder {
        CollectionBuilder::default()
    }

    /// Get the collection's unique identifier.
    pub fn id(&self) -> &CollectionId {
        &self.id
    }

    /// Get the collection method.
    pub fn method(&self) -> CollectionMethod {
        self.method
    }

    /// Get the source ID.
    pub fn source_id(&self) -> &SourceId {
        &self.source_id
    }

    /// Get the collector name.
    pub fn collector(&self) -> Option<&str> {
        self.collector.as_deref()
    }

    /// Get the collector version.
    pub fn collector_version(&self) -> Option<&str> {
        self.collector_version.as_deref()
    }

    /// Get the collection timestamp.
    pub fn collected_at(&self) -> Timestamp {
        self.collected_at
    }

    /// Get the duration.
    pub fn duration_ms(&self) -> Option<u64> {
        self.duration_ms
    }

    /// Get the parameters.
    pub fn parameters(&self) -> &IndexMap<String, AttributeValue> {
        &self.parameters
    }

    /// Get a specific parameter.
    pub fn parameter(&self, key: &str) -> Option<&AttributeValue> {
        self.parameters.get(key)
    }

    /// Check if collection was successful.
    pub fn is_success(&self) -> bool {
        self.success
    }

    /// Get the error message.
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// Get the attributes.
    pub fn attributes(&self) -> &IndexMap<String, Attribute> {
        &self.attributes
    }

    /// Get the schema version.
    pub fn schema_version(&self) -> SchemaVersion {
        self.schema_version
    }

    /// Get the custom type string.
    pub fn custom_type(&self) -> Option<&str> {
        self.custom_type.as_deref()
    }
}

impl Versioned for Collection {
    fn schema_version(&self) -> SchemaVersion {
        self.schema_version
    }
}

impl fmt::Display for Collection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} from {} [{}]", self.method, self.source_id, self.id)
    }
}

/// Builder for constructing Collection instances.
#[derive(Debug, Default, Clone)]
pub struct CollectionBuilder {
    id: Option<CollectionId>,
    method: Option<CollectionMethod>,
    source_id: Option<SourceId>,
    collector: Option<String>,
    collector_version: Option<String>,
    collected_at: Option<Timestamp>,
    duration_ms: Option<u64>,
    parameters: IndexMap<String, AttributeValue>,
    success: Option<bool>,
    error: Option<String>,
    attributes: IndexMap<String, Attribute>,
    custom_type: Option<String>,
}

impl CollectionBuilder {
    /// Set the collection ID (generated if not provided).
    pub fn id(mut self, id: CollectionId) -> Self {
        self.id = Some(id);
        self
    }

    /// Set the collection method (required).
    pub fn method(mut self, method: CollectionMethod) -> Self {
        self.method = Some(method);
        self
    }

    /// Set the source ID (required).
    pub fn source_id(mut self, source_id: SourceId) -> Self {
        self.source_id = Some(source_id);
        self
    }

    /// Set the collector name.
    pub fn collector(mut self, collector: impl Into<String>) -> Self {
        self.collector = Some(collector.into());
        self
    }

    /// Set the collector version.
    pub fn collector_version(mut self, version: impl Into<String>) -> Self {
        self.collector_version = Some(version.into());
        self
    }

    /// Set the collection timestamp (defaults to now).
    pub fn collected_at(mut self, collected_at: Timestamp) -> Self {
        self.collected_at = Some(collected_at);
        self
    }

    /// Set the duration in milliseconds.
    pub fn duration_ms(mut self, duration_ms: u64) -> Self {
        self.duration_ms = Some(duration_ms);
        self
    }

    /// Add a parameter.
    pub fn parameter(mut self, key: impl Into<String>, value: AttributeValue) -> Self {
        self.parameters.insert(key.into(), value);
        self
    }

    /// Add multiple parameters.
    pub fn parameters(
        mut self,
        parameters: impl IntoIterator<Item = (String, AttributeValue)>,
    ) -> Self {
        self.parameters.extend(parameters);
        self
    }

    /// Set success status (defaults to true).
    pub fn success(mut self, success: bool) -> Self {
        self.success = Some(success);
        self
    }

    /// Set error message.
    pub fn error(mut self, error: impl Into<String>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Add an attribute.
    pub fn attribute(mut self, attribute: Attribute) -> Self {
        self.attributes.insert(attribute.key.clone(), attribute);
        self
    }

    /// Set the custom type string (for CollectionMethod::Custom).
    pub fn custom_type(mut self, custom_type: impl Into<String>) -> Self {
        self.custom_type = Some(custom_type.into());
        self
    }

    /// Build the collection.
    pub fn build(self) -> Result<Collection> {
        let id = self.id.unwrap_or_default();
        let method = self
            .method
            .ok_or_else(|| Error::invalid_collection("method is required"))?;
        let source_id = self
            .source_id
            .ok_or_else(|| Error::invalid_collection("source_id is required"))?;
        let now = Timestamp::now();

        if method == CollectionMethod::Custom && self.custom_type.is_none() {
            return Err(Error::invalid_collection(
                "custom_type is required when method is Custom",
            ));
        }

        let collection = Collection {
            id,
            method,
            source_id,
            collector: self.collector,
            collector_version: self.collector_version,
            collected_at: self.collected_at.unwrap_or(now),
            duration_ms: self.duration_ms,
            parameters: self.parameters,
            success: self.success.unwrap_or(true),
            error: self.error,
            attributes: self.attributes,
            schema_version: SchemaVersion::CURRENT,
            custom_type: self.custom_type,
        };

        collection
            .validate()
            .map_err(|e| Error::validation(e.to_string()))?;
        Ok(collection)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intelligence::attribute::AttributeValue;
    use crate::types::identifiers::SourceId;
    use std::str::FromStr;

    #[test]
    fn test_collection_builder() {
        let source_id = SourceId::new();
        let collection = Collection::builder()
            .method(CollectionMethod::DnsQuery)
            .source_id(source_id)
            .collector("mcore-dns")
            .collector_version("0.1.0")
            .parameter("query_type", AttributeValue::String("A".to_string()))
            .parameter("resolver", AttributeValue::String("8.8.8.8".to_string()))
            .duration_ms(150)
            .build()
            .unwrap();

        assert_eq!(collection.method(), CollectionMethod::DnsQuery);
        assert_eq!(collection.source_id(), &source_id);
        assert_eq!(collection.collector(), Some("mcore-dns"));
        assert_eq!(collection.collector_version(), Some("0.1.0"));
        assert_eq!(collection.duration_ms(), Some(150));
        assert_eq!(
            collection.parameter("query_type"),
            Some(&AttributeValue::String("A".to_string()))
        );
        assert!(collection.is_success());
    }

    #[test]
    fn test_collection_builder_missing_fields() {
        let source_id = SourceId::new();

        let result = Collection::builder().source_id(source_id).build();
        assert!(result.is_err());

        let result = Collection::builder()
            .method(CollectionMethod::DnsQuery)
            .build();
        assert!(result.is_err());
    }

    #[test]
    fn test_collection_custom_type_required() {
        let source_id = SourceId::new();

        let result = Collection::builder()
            .method(CollectionMethod::Custom)
            .source_id(source_id)
            .build();
        assert!(result.is_err());

        let collection = Collection::builder()
            .method(CollectionMethod::Custom)
            .source_id(source_id)
            .custom_type("my_custom_method")
            .build()
            .unwrap();
        assert_eq!(collection.custom_type(), Some("my_custom_method"));
    }

    #[test]
    fn test_collection_failed() {
        let source_id = SourceId::new();
        let collection = Collection::builder()
            .method(CollectionMethod::ApiQuery)
            .source_id(source_id)
            .success(false)
            .error("Rate limited")
            .build()
            .unwrap();

        assert!(!collection.is_success());
        assert_eq!(collection.error(), Some("Rate limited"));
    }

    #[test]
    fn test_collection_serialization() {
        let source_id = SourceId::new();
        let collection = Collection::builder()
            .method(CollectionMethod::DnsQuery)
            .source_id(source_id)
            .build()
            .unwrap();

        let json = serde_json::to_string(&collection).unwrap();
        let deserialized: Collection = serde_json::from_str(&json).unwrap();
        assert_eq!(collection, deserialized);
    }

    #[test]
    fn test_collection_method_display() {
        assert_eq!(CollectionMethod::DnsQuery.to_string(), "dns_query");
        assert_eq!(CollectionMethod::Custom.to_string(), "custom");
    }

    #[test]
    fn test_collection_method_from_str() {
        assert_eq!(
            CollectionMethod::from_str("dns_query").unwrap(),
            CollectionMethod::DnsQuery
        );
        assert_eq!(
            CollectionMethod::from_str("api_query").unwrap(),
            CollectionMethod::ApiQuery
        );
        assert!(CollectionMethod::from_str("unknown").is_err());
    }
}
