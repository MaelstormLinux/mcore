//! Schema definitions and registry for Maemstorm serialization.
//!
//! Manages schema versions, compatibility checks, and validation for
//! all Maemstorm data structures.

use crate::error::{Error, Result};
use crate::types::version::{SchemaCompatibility as TypeSchemaCompatibility, SchemaVersion};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;

/// A schema definition for a data type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Schema {
    /// Schema name (e.g., "entity", "relationship").
    pub name: String,
    /// Schema version.
    pub version: SchemaVersion,
    /// JSON Schema document.
    pub json_schema: serde_json::Value,
    /// Description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Supported versions (for migration).
    #[serde(default)]
    pub supported_versions: Vec<SchemaVersion>,
}

impl Schema {
    /// Create a new schema.
    pub fn new(
        name: impl Into<String>,
        version: SchemaVersion,
        json_schema: serde_json::Value,
    ) -> Self {
        Self {
            name: name.into(),
            version,
            json_schema,
            description: None,
            supported_versions: Vec::new(),
        }
    }

    /// Set the description.
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Add a supported version.
    pub fn with_supported_version(mut self, version: SchemaVersion) -> Self {
        self.supported_versions.push(version);
        self
    }

    /// Get the schema name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Get the schema version.
    pub fn version(&self) -> SchemaVersion {
        self.version
    }

    /// Get the JSON schema.
    pub fn json_schema(&self) -> &serde_json::Value {
        &self.json_schema
    }

    /// Get the description.
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// Get supported versions.
    pub fn supported_versions(&self) -> &[SchemaVersion] {
        &self.supported_versions
    }

    /// Check if a version is supported.
    pub fn supports_version(&self, version: &SchemaVersion) -> bool {
        version == &self.version || self.supported_versions.contains(version)
    }
}

impl fmt::Display for Schema {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} v{}", self.name, self.version)
    }
}

/// Registry of schemas for validation and migration.
#[derive(Debug, Default, Clone)]
pub struct SchemaRegistry {
    schemas: HashMap<String, Vec<Schema>>,
    latest_versions: HashMap<String, SchemaVersion>,
}

impl SchemaRegistry {
    /// Create a new empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a schema.
    pub fn register(&mut self, schema: Schema) {
        let name = schema.name().to_string();
        let version = schema.version();

        self.schemas.entry(name.clone()).or_default().push(schema);
        self.latest_versions.insert(name, version);
    }

    /// Get a schema by name and version.
    pub fn get(&self, name: &str, version: &SchemaVersion) -> Option<&Schema> {
        self.schemas
            .get(name)?
            .iter()
            .find(|s| s.version() == *version)
    }

    /// Get the latest schema for a name.
    pub fn get_latest(&self, name: &str) -> Option<&Schema> {
        let version = self.latest_versions.get(name)?;
        self.get(name, version)
    }

    /// Get all versions for a schema name.
    pub fn versions(&self, name: &str) -> Option<&[Schema]> {
        self.schemas.get(name).map(|v| v.as_slice())
    }

    /// Check if a schema name is registered.
    pub fn contains(&self, name: &str) -> bool {
        self.schemas.contains_key(name)
    }

    /// Get all registered schema names.
    pub fn schema_names(&self) -> Vec<&str> {
        self.schemas.keys().map(|s| s.as_str()).collect()
    }

    /// Validate data against a schema.
    pub fn validate(
        &self,
        name: &str,
        version: &SchemaVersion,
        data: &serde_json::Value,
    ) -> Result<()> {
        let schema = self.get(name, version).ok_or_else(|| {
            Error::schema_validation(format!("schema not found: {} v{}", name, version))
        })?;

        // Use jsonschema crate for validation if available, otherwise basic check
        // For now, we do a basic structural check
        self.basic_validate(&schema.json_schema, data, &format!("{} v{}", name, version))
    }

    /// Validate data against the latest schema.
    pub fn validate_latest(&self, name: &str, data: &serde_json::Value) -> Result<()> {
        let schema = self
            .get_latest(name)
            .ok_or_else(|| Error::schema_validation(format!("schema not found: {}", name)))?;
        self.basic_validate(&schema.json_schema, data, &schema.to_string())
    }

    /// Basic validation without external schema validator.
    fn basic_validate(
        &self,
        json_schema: &serde_json::Value,
        data: &serde_json::Value,
        context: &str,
    ) -> Result<()> {
        // Check required fields if present in schema
        if let Some(required) = json_schema.get("required").and_then(|v| v.as_array()) {
            if let Some(obj) = data.as_object() {
                for field in required {
                    if let Some(field_name) = field.as_str() {
                        if !obj.contains_key(field_name) {
                            return Err(Error::schema_validation(format!(
                                "{} missing required field: {}",
                                context, field_name
                            )));
                        }
                    }
                }
            }
        }

        // Check type if present
        if let Some(expected_type) = json_schema.get("type").and_then(|v| v.as_str()) {
            let actual_type = match data {
                serde_json::Value::Null => "null",
                serde_json::Value::Bool(_) => "boolean",
                serde_json::Value::Number(_) => "number",
                serde_json::Value::String(_) => "string",
                serde_json::Value::Array(_) => "array",
                serde_json::Value::Object(_) => "object",
            };
            if expected_type != actual_type
                && !(expected_type == "number" && matches!(data, serde_json::Value::Number(_)))
            {
                return Err(Error::schema_validation(format!(
                    "{} type mismatch: expected {}, got {}",
                    context, expected_type, actual_type
                )));
            }
        }

        Ok(())
    }

    /// Check compatibility between two schema versions.
    pub fn check_compatibility(
        &self,
        _name: &str,
        data_version: &SchemaVersion,
        expected_version: &SchemaVersion,
    ) -> TypeSchemaCompatibility {
        TypeSchemaCompatibility::check(*data_version, *expected_version)
    }
}

/// Trait for types that have a schema.
pub trait HasSchema {
    /// The schema name for this type.
    const SCHEMA_NAME: &'static str;

    /// Get the current schema version for this type.
    fn schema_version() -> SchemaVersion;

    /// Get the JSON schema for this type.
    fn json_schema() -> serde_json::Value;

    /// Register this type's schema in a registry.
    fn register_schema(registry: &mut SchemaRegistry) {
        let schema = Schema::new(
            Self::SCHEMA_NAME,
            Self::schema_version(),
            Self::json_schema(),
        );
        registry.register(schema);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::version::SchemaVersion;

    #[test]
    fn test_schema_creation() {
        let schema = Schema::new(
            "test",
            SchemaVersion::new(1, 0, 0),
            serde_json::json!({
                "type": "object",
                "required": ["id"]
            }),
        )
        .with_description("Test schema")
        .with_supported_version(SchemaVersion::new(1, 0, 0));

        assert_eq!(schema.name(), "test");
        assert_eq!(schema.version(), SchemaVersion::new(1, 0, 0));
        assert_eq!(schema.description(), Some("Test schema"));
        assert!(schema.supports_version(&SchemaVersion::new(1, 0, 0)));
    }

    #[test]
    fn test_schema_registry() {
        let mut registry = SchemaRegistry::new();
        let schema = Schema::new("test", SchemaVersion::new(1, 0, 0), serde_json::json!({}));
        registry.register(schema);

        assert!(registry.contains("test"));
        assert_eq!(registry.schema_names(), vec!["test"]);
        assert!(registry.get_latest("test").is_some());
        assert!(registry.get("test", &SchemaVersion::new(1, 0, 0)).is_some());
        assert!(registry.get("test", &SchemaVersion::new(2, 0, 0)).is_none());
    }

    #[test]
    fn test_schema_registry_multiple_versions() {
        let mut registry = SchemaRegistry::new();
        registry.register(Schema::new(
            "test",
            SchemaVersion::new(1, 0, 0),
            serde_json::json!({}),
        ));
        registry.register(Schema::new(
            "test",
            SchemaVersion::new(1, 1, 0),
            serde_json::json!({}),
        ));

        let versions = registry.versions("test").unwrap();
        assert_eq!(versions.len(), 2);

        let latest = registry.get_latest("test").unwrap();
        assert_eq!(latest.version(), SchemaVersion::new(1, 1, 0));
    }

    #[test]
    fn test_schema_validation_required() {
        let mut registry = SchemaRegistry::new();
        registry.register(Schema::new(
            "test",
            SchemaVersion::new(1, 0, 0),
            serde_json::json!({
                "type": "object",
                "required": ["id", "name"]
            }),
        ));

        // Valid data
        let data = serde_json::json!({"id": "123", "name": "test"});
        assert!(
            registry
                .validate("test", &SchemaVersion::new(1, 0, 0), &data)
                .is_ok()
        );

        // Missing required field
        let data = serde_json::json!({"id": "123"});
        assert!(
            registry
                .validate("test", &SchemaVersion::new(1, 0, 0), &data)
                .is_err()
        );
    }

    #[test]
    fn test_schema_validation_type() {
        let mut registry = SchemaRegistry::new();
        registry.register(Schema::new(
            "test",
            SchemaVersion::new(1, 0, 0),
            serde_json::json!({
                "type": "object"
            }),
        ));

        // Valid object
        let data = serde_json::json!({"key": "value"});
        assert!(
            registry
                .validate("test", &SchemaVersion::new(1, 0, 0), &data)
                .is_ok()
        );

        // Invalid type (string instead of object)
        let data = serde_json::json!("not an object");
        assert!(
            registry
                .validate("test", &SchemaVersion::new(1, 0, 0), &data)
                .is_err()
        );
    }

    #[test]
    fn test_schema_compatibility() {
        let registry = SchemaRegistry::new();
        let compat = registry.check_compatibility(
            "test",
            &SchemaVersion::new(1, 0, 0),
            &SchemaVersion::new(1, 2, 0),
        );
        assert!(compat.is_compatible());

        let compat = registry.check_compatibility(
            "test",
            &SchemaVersion::new(1, 0, 0),
            &SchemaVersion::new(2, 0, 0),
        );
        assert!(!compat.is_compatible());
    }
}
