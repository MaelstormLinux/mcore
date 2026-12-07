//! Attribute data model for Maemstorm intelligence.
//!
//! Attributes provide flexible key-value metadata for entities,
//! relationships, and observations.

use crate::error::{Error, Result};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;

/// Attribute value types.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "type", content = "value")]
pub enum AttributeValue {
    /// String value.
    String(String),
    /// Integer value (i64).
    Integer(i64),
    /// Floating-point value (f64).
    Float(f64),
    /// Boolean value.
    Boolean(bool),
    /// Array of values.
    Array(Vec<AttributeValue>),
    /// Object (nested attributes).
    Object(indexmap::IndexMap<String, AttributeValue>),
    /// Timestamp value.
    Timestamp(crate::types::timestamps::Timestamp),
    /// Null/empty value.
    Null,
}

impl AttributeValue {
    /// Create a string attribute value.
    pub fn string(s: impl Into<String>) -> Self {
        Self::String(s.into())
    }

    /// Create an integer attribute value.
    pub fn integer(i: i64) -> Self {
        Self::Integer(i)
    }

    /// Create a float attribute value.
    pub fn float(f: f64) -> Self {
        Self::Float(f)
    }

    /// Create a boolean attribute value.
    pub fn boolean(b: bool) -> Self {
        Self::Boolean(b)
    }

    /// Create an array attribute value.
    pub fn array(arr: Vec<AttributeValue>) -> Self {
        Self::Array(arr)
    }

    /// Create an object attribute value.
    pub fn object(obj: indexmap::IndexMap<String, AttributeValue>) -> Self {
        Self::Object(obj)
    }

    /// Create a timestamp attribute value.
    pub fn timestamp(ts: crate::types::timestamps::Timestamp) -> Self {
        Self::Timestamp(ts)
    }

    /// Create a null attribute value.
    pub fn null() -> Self {
        Self::Null
    }

    /// Get the value as a string, if it's a string.
    pub fn as_string(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s),
            _ => None,
        }
    }

    /// Get the value as an integer, if it's an integer.
    pub fn as_integer(&self) -> Option<i64> {
        match self {
            Self::Integer(i) => Some(*i),
            _ => None,
        }
    }

    /// Get the value as a float, if it's a float.
    pub fn as_float(&self) -> Option<f64> {
        match self {
            Self::Float(f) => Some(*f),
            _ => None,
        }
    }

    /// Get the value as a boolean, if it's a boolean.
    pub fn as_boolean(&self) -> Option<bool> {
        match self {
            Self::Boolean(b) => Some(*b),
            _ => None,
        }
    }

    /// Get the value as an array, if it's an array.
    pub fn as_array(&self) -> Option<&Vec<AttributeValue>> {
        match self {
            Self::Array(arr) => Some(arr),
            _ => None,
        }
    }

    /// Get the value as an object, if it's an object.
    pub fn as_object(&self) -> Option<&indexmap::IndexMap<String, AttributeValue>> {
        match self {
            Self::Object(obj) => Some(obj),
            _ => None,
        }
    }

    /// Get the value as a timestamp, if it's a timestamp.
    pub fn as_timestamp(&self) -> Option<crate::types::timestamps::Timestamp> {
        match self {
            Self::Timestamp(ts) => Some(*ts),
            _ => None,
        }
    }

    /// Check if the value is null.
    pub fn is_null(&self) -> bool {
        matches!(self, Self::Null)
    }

    /// Convert to a JSON value.
    pub fn to_json(&self) -> serde_json::Value {
        match self {
            Self::String(s) => serde_json::Value::String(s.clone()),
            Self::Integer(i) => serde_json::Value::Number((*i).into()),
            Self::Float(f) => serde_json::Number::from_f64(*f)
                .map(serde_json::Value::Number)
                .unwrap_or(serde_json::Value::Null),
            Self::Boolean(b) => serde_json::Value::Bool(*b),
            Self::Array(arr) => serde_json::Value::Array(arr.iter().map(|v| v.to_json()).collect()),
            Self::Object(obj) => serde_json::Value::Object(
                obj.iter().map(|(k, v)| (k.clone(), v.to_json())).collect(),
            ),
            Self::Timestamp(ts) => serde_json::Value::String(ts.to_rfc3339()),
            Self::Null => serde_json::Value::Null,
        }
    }
}

impl fmt::Display for AttributeValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::String(s) => write!(f, "{}", s),
            Self::Integer(i) => write!(f, "{}", i),
            Self::Float(fl) => write!(f, "{}", fl),
            Self::Boolean(b) => write!(f, "{}", b),
            Self::Array(arr) => {
                write!(f, "[")?;
                for (i, v) in arr.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", v)?;
                }
                write!(f, "]")
            }
            Self::Object(obj) => {
                write!(f, "{{")?;
                for (i, (k, v)) in obj.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}: {}", k, v)?;
                }
                write!(f, "}}")
            }
            Self::Timestamp(ts) => write!(f, "{}", ts),
            Self::Null => write!(f, "null"),
        }
    }
}

impl From<String> for AttributeValue {
    fn from(s: String) -> Self {
        Self::String(s)
    }
}

impl From<&str> for AttributeValue {
    fn from(s: &str) -> Self {
        Self::String(s.to_string())
    }
}

impl From<i64> for AttributeValue {
    fn from(i: i64) -> Self {
        Self::Integer(i)
    }
}

impl From<i32> for AttributeValue {
    fn from(i: i32) -> Self {
        Self::Integer(i as i64)
    }
}

impl From<f64> for AttributeValue {
    fn from(f: f64) -> Self {
        Self::Float(f)
    }
}

impl From<f32> for AttributeValue {
    fn from(f: f32) -> Self {
        Self::Float(f as f64)
    }
}

impl From<bool> for AttributeValue {
    fn from(b: bool) -> Self {
        Self::Boolean(b)
    }
}

impl From<Vec<AttributeValue>> for AttributeValue {
    fn from(arr: Vec<AttributeValue>) -> Self {
        Self::Array(arr)
    }
}

impl From<indexmap::IndexMap<String, AttributeValue>> for AttributeValue {
    fn from(obj: indexmap::IndexMap<String, AttributeValue>) -> Self {
        Self::Object(obj)
    }
}

impl From<crate::types::timestamps::Timestamp> for AttributeValue {
    fn from(ts: crate::types::timestamps::Timestamp) -> Self {
        Self::Timestamp(ts)
    }
}

/// A key-value attribute with metadata.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Attribute {
    /// Attribute key (name).
    pub key: String,
    /// Attribute value.
    pub value: AttributeValue,
    /// Optional description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Source identifiers that provided this attribute.
    #[serde(default)]
    pub source_ids: Vec<crate::types::identifiers::SourceId>,
    /// Whether this attribute is derived/computed.
    #[serde(default)]
    pub derived: bool,
}

impl Attribute {
    /// Create a new attribute.
    pub fn new(key: impl Into<String>, value: impl Into<AttributeValue>) -> Self {
        Self {
            key: key.into(),
            value: value.into(),
            description: None,
            source_ids: Vec::new(),
            derived: false,
        }
    }

    /// Create a new attribute with description.
    pub fn with_description(
        key: impl Into<String>,
        value: impl Into<AttributeValue>,
        description: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            value: value.into(),
            description: Some(description.into()),
            source_ids: Vec::new(),
            derived: false,
        }
    }

    /// Create a derived attribute.
    pub fn derived(key: impl Into<String>, value: impl Into<AttributeValue>) -> Self {
        Self {
            key: key.into(),
            value: value.into(),
            description: None,
            source_ids: Vec::new(),
            derived: true,
        }
    }

    /// Get the attribute key.
    pub fn key(&self) -> &str {
        &self.key
    }

    /// Get the attribute value.
    pub fn value(&self) -> &AttributeValue {
        &self.value
    }

    /// Get the description.
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// Get the source IDs.
    pub fn source_ids(&self) -> &[crate::types::identifiers::SourceId] {
        &self.source_ids
    }

    /// Check if this attribute is derived.
    pub fn is_derived(&self) -> bool {
        self.derived
    }

    /// Set the value (mutable).
    pub fn set_value(&mut self, value: impl Into<AttributeValue>) {
        self.value = value.into();
    }

    /// Set the description (mutable).
    pub fn set_description(&mut self, description: Option<String>) {
        self.description = description;
    }

    /// Add a source ID (mutable).
    pub fn add_source_id(&mut self, source_id: crate::types::identifiers::SourceId) {
        if !self.source_ids.contains(&source_id) {
            self.source_ids.push(source_id);
        }
    }

    /// Mark as derived (mutable).
    pub fn mark_derived(&mut self) {
        self.derived = true;
    }
}

impl fmt::Display for Attribute {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} = {}", self.key, self.value)
    }
}

/// Builder for constructing Attribute instances.
#[derive(Debug, Default, Clone)]
pub struct AttributeBuilder {
    key: Option<String>,
    value: Option<AttributeValue>,
    description: Option<String>,
    source_ids: Vec<crate::types::identifiers::SourceId>,
    derived: bool,
}

impl AttributeBuilder {
    /// Set the attribute key (required).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Set the attribute value (required).
    pub fn value(mut self, value: impl Into<AttributeValue>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Set the description.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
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

    /// Mark as derived.
    pub fn derived(mut self, derived: bool) -> Self {
        self.derived = derived;
        self
    }

    /// Build the attribute.
    pub fn build(self) -> Result<Attribute> {
        let key = self
            .key
            .ok_or_else(|| Error::invalid_attribute("key is required"))?;
        let value = self
            .value
            .ok_or_else(|| Error::invalid_attribute("value is required"))?;

        Ok(Attribute {
            key,
            value,
            description: self.description,
            source_ids: self.source_ids,
            derived: self.derived,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::identifiers::SourceId;

    #[test]
    fn test_attribute_value_types() {
        let v = AttributeValue::string("test");
        assert_eq!(v.as_string(), Some("test"));

        let v = AttributeValue::integer(42);
        assert_eq!(v.as_integer(), Some(42));

        let v = AttributeValue::float(3.14);
        assert_eq!(v.as_float(), Some(3.14));

        let v = AttributeValue::boolean(true);
        assert_eq!(v.as_boolean(), Some(true));

        let v = AttributeValue::array(vec![AttributeValue::integer(1), AttributeValue::integer(2)]);
        assert_eq!(v.as_array().unwrap().len(), 2);

        let mut obj = indexmap::IndexMap::new();
        obj.insert("key".to_string(), AttributeValue::string("value"));
        let v = AttributeValue::object(obj);
        assert_eq!(
            v.as_object().unwrap().get("key"),
            Some(&AttributeValue::string("value"))
        );
    }

    #[test]
    fn test_attribute_value_conversions() {
        let v: AttributeValue = "test".into();
        assert_eq!(v, AttributeValue::string("test"));

        let v: AttributeValue = 42i64.into();
        assert_eq!(v, AttributeValue::integer(42));

        let v: AttributeValue = 3.14f64.into();
        assert_eq!(v, AttributeValue::float(3.14));

        let v: AttributeValue = true.into();
        assert_eq!(v, AttributeValue::boolean(true));
    }

    #[test]
    fn test_attribute_creation() {
        let attr = Attribute::new("test_key", "test_value");
        assert_eq!(attr.key(), "test_key");
        assert_eq!(attr.value().as_string(), Some("test_value"));

        let attr = Attribute::with_description("key", 42, "an integer");
        assert_eq!(attr.description(), Some("an integer"));
    }

    #[test]
    fn test_attribute_derived() {
        let attr = Attribute::derived("computed", "value");
        assert!(attr.is_derived());

        let mut attr = Attribute::new("key", "value");
        assert!(!attr.is_derived());
        attr.mark_derived();
        assert!(attr.is_derived());
    }

    #[test]
    fn test_attribute_sources() {
        let source_id = SourceId::new();
        let mut attr = Attribute::new("key", "value");
        attr.add_source_id(source_id);
        assert_eq!(attr.source_ids().len(), 1);

        // Adding same source again should not duplicate
        attr.add_source_id(source_id);
        assert_eq!(attr.source_ids().len(), 1);
    }

    #[test]
    fn test_attribute_builder() {
        let attr = AttributeBuilder::default()
            .key("test")
            .value("value")
            .description("test attribute")
            .build()
            .unwrap();

        assert_eq!(attr.key(), "test");
        assert_eq!(attr.value().as_string(), Some("value"));
        assert_eq!(attr.description(), Some("test attribute"));
    }

    #[test]
    fn test_attribute_builder_missing_key() {
        let result = AttributeBuilder::default().value("value").build();
        assert!(result.is_err());
    }

    #[test]
    fn test_attribute_builder_missing_value() {
        let result = AttributeBuilder::default().key("test").build();
        assert!(result.is_err());
    }

    #[test]
    fn test_attribute_serialization() {
        let attr = Attribute::new("test", 42);
        let json = serde_json::to_string(&attr).unwrap();
        let deserialized: Attribute = serde_json::from_str(&json).unwrap();
        assert_eq!(attr, deserialized);
    }

    #[test]
    fn test_attribute_value_serialization() {
        let v = AttributeValue::string("test");
        let json = serde_json::to_string(&v).unwrap();
        assert!(json.contains("\"type\":\"string\""));
        assert!(json.contains("\"value\":\"test\""));

        let v = AttributeValue::integer(42);
        let json = serde_json::to_string(&v).unwrap();
        assert!(json.contains("\"type\":\"integer\""));
        assert!(json.contains("\"value\":42"));
    }
}
