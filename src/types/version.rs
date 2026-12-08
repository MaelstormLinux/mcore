//! Schema versioning for Maemstorm data structures.
//!
//! Provides explicit version management for serialized data to ensure
//! forward and backward compatibility across Maemstorm utilities.

use crate::error::{Error, Result};
use semver::{Version, VersionReq};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// Error type for version operations.
#[derive(Debug, thiserror::Error, Clone, PartialEq, Eq)]
pub enum VersionedError {
    #[error("invalid version format: {0}")]
    InvalidFormat(String),

    #[error("version requirement not satisfied: required {required}, found {found}")]
    RequirementNotMet { required: String, found: String },

    #[error("unsupported major version: {0}")]
    UnsupportedMajor(u64),

    #[error("breaking change detected: {0}")]
    BreakingChange(String),
}

/// Schema version using semantic versioning.
/// Stored as (major, minor, patch) tuple for Copy support.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SchemaVersion {
    major: u64,
    minor: u64,
    patch: u64,
}

impl SchemaVersion {
    /// Current schema version for mcore.
    pub const CURRENT: SchemaVersion = SchemaVersion {
        major: 0,
        minor: 1,
        patch: 0,
    };

    /// Create a new schema version.
    pub const fn new(major: u64, minor: u64, patch: u64) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }

    /// Parse a version from a string.
    pub fn parse(s: &str) -> Result<Self> {
        let version = Version::from_str(s).map_err(|e| Error::schema_validation(e.to_string()))?;
        Ok(Self::new(version.major, version.minor, version.patch))
    }

    /// Get the major version number.
    pub const fn major(&self) -> u64 {
        self.major
    }

    /// Get the minor version number.
    pub const fn minor(&self) -> u64 {
        self.minor
    }

    /// Get the patch version number.
    pub const fn patch(&self) -> u64 {
        self.patch
    }

    /// Get the pre-release identifiers (not stored, returns empty).
    pub const fn pre_release(&self) -> &str {
        ""
    }

    /// Get the build metadata (not stored, returns empty).
    pub const fn build(&self) -> &str {
        ""
    }

    /// Check if this version satisfies a requirement.
    pub fn satisfies(&self, req: &str) -> Result<bool> {
        let version = Version::new(self.major, self.minor, self.patch);
        let version_req =
            VersionReq::from_str(req).map_err(|e| Error::schema_validation(e.to_string()))?;
        Ok(version_req.matches(&version))
    }

    /// Check if this version is compatible with another (same major version).
    pub const fn is_compatible_with(&self, other: &SchemaVersion) -> bool {
        self.major == other.major
    }

    /// Check if this is a breaking change from another version.
    pub const fn is_breaking_change_from(&self, other: &SchemaVersion) -> bool {
        self.major != other.major
    }

    /// Get the next patch version.
    pub const fn next_patch(&self) -> Self {
        Self::new(self.major, self.minor, self.patch + 1)
    }

    /// Get the next minor version (resets patch).
    pub const fn next_minor(&self) -> Self {
        Self::new(self.major, self.minor + 1, 0)
    }

    /// Get the next major version (resets minor and patch).
    pub const fn next_major(&self) -> Self {
        Self::new(self.major + 1, 0, 0)
    }
}

impl Default for SchemaVersion {
    fn default() -> Self {
        Self::CURRENT
    }
}

impl fmt::Display for SchemaVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

impl FromStr for SchemaVersion {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        Self::parse(s)
    }
}

impl From<Version> for SchemaVersion {
    fn from(v: Version) -> Self {
        Self::new(v.major, v.minor, v.patch)
    }
}

impl From<SchemaVersion> for Version {
    fn from(v: SchemaVersion) -> Self {
        Version::new(v.major, v.minor, v.patch)
    }
}

/// Trait for types that carry a schema version.
pub trait Versioned {
    /// The schema version of this data.
    fn schema_version(&self) -> SchemaVersion;

    /// Check if this data is compatible with the current schema version.
    fn is_compatible(&self) -> bool {
        self.schema_version()
            .is_compatible_with(&SchemaVersion::CURRENT)
    }

    /// Get the migration path to the current version, if needed.
    fn migration_path(&self) -> Option<Vec<SchemaVersion>> {
        let current = SchemaVersion::CURRENT;
        let this = self.schema_version();
        if this.is_compatible_with(&current) {
            None
        } else {
            Some(vec![this, current])
        }
    }
}

/// Schema compatibility information.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchemaCompatibility {
    /// The version of the data being checked.
    pub data_version: SchemaVersion,
    /// The expected/current schema version.
    pub expected_version: SchemaVersion,
    /// Whether the data is compatible.
    pub compatible: bool,
    /// Whether a migration is required.
    pub migration_required: bool,
    /// Description of any breaking changes.
    pub breaking_changes: Vec<String>,
    /// Migration steps if applicable.
    pub migration_steps: Vec<String>,
}

impl SchemaCompatibility {
    /// Check compatibility between two versions.
    pub fn check(data_version: SchemaVersion, expected_version: SchemaVersion) -> Self {
        let compatible = data_version.is_compatible_with(&expected_version);
        let migration_required = !compatible;
        let breaking_changes = if data_version.is_breaking_change_from(&expected_version) {
            vec![format!(
                "Major version change from {} to {}",
                data_version, expected_version
            )]
        } else {
            vec![]
        };
        let migration_steps = if migration_required {
            vec!["Run migration tool to update data format".to_string()]
        } else {
            vec![]
        };

        Self {
            data_version,
            expected_version,
            compatible,
            migration_required,
            breaking_changes,
            migration_steps,
        }
    }

    /// Check if compatible.
    pub fn is_compatible(&self) -> bool {
        self.compatible
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_schema_version_creation() {
        let v = SchemaVersion::new(1, 2, 3);
        assert_eq!(v.major(), 1);
        assert_eq!(v.minor(), 2);
        assert_eq!(v.patch(), 3);
    }

    #[test]
    fn test_schema_version_parse() {
        let v = SchemaVersion::parse("1.2.3").unwrap();
        assert_eq!(v.major(), 1);
        assert_eq!(v.minor(), 2);
        assert_eq!(v.patch(), 3);
    }

    #[test]
    fn test_schema_version_parse_invalid() {
        let result = SchemaVersion::parse("not-a-version");
        assert!(result.is_err());
    }

    #[test]
    fn test_schema_version_satisfies() {
        let v = SchemaVersion::parse("1.2.3").unwrap();
        assert!(v.satisfies(">=1.0.0").unwrap());
        assert!(v.satisfies("^1.0.0").unwrap());
        assert!(!v.satisfies(">=2.0.0").unwrap());
    }

    #[test]
    fn test_schema_version_compatibility() {
        let v1 = SchemaVersion::parse("1.0.0").unwrap();
        let v2 = SchemaVersion::parse("1.2.3").unwrap();
        let v3 = SchemaVersion::parse("2.0.0").unwrap();

        assert!(v1.is_compatible_with(&v2));
        assert!(v2.is_compatible_with(&v1));
        assert!(!v1.is_compatible_with(&v3));
        assert!(!v3.is_compatible_with(&v1));
    }

    #[test]
    fn test_schema_version_breaking_change() {
        let v1 = SchemaVersion::parse("1.0.0").unwrap();
        let v2 = SchemaVersion::parse("1.5.0").unwrap();
        let v3 = SchemaVersion::parse("2.0.0").unwrap();

        assert!(!v1.is_breaking_change_from(&v2));
        assert!(!v2.is_breaking_change_from(&v1));
        assert!(v1.is_breaking_change_from(&v3));
        assert!(v3.is_breaking_change_from(&v1));
    }

    #[test]
    fn test_schema_version_next() {
        let v = SchemaVersion::parse("1.2.3").unwrap();
        assert_eq!(v.next_patch().to_string(), "1.2.4");
        assert_eq!(v.next_minor().to_string(), "1.3.0");
        assert_eq!(v.next_major().to_string(), "2.0.0");
    }

    #[test]
    fn test_schema_version_serialization() {
        let v = SchemaVersion::parse("1.2.3").unwrap();
        let json = serde_json::to_string(&v).unwrap();
        assert_eq!(json, "{\"major\":1,\"minor\":2,\"patch\":3}");
        let deserialized: SchemaVersion = serde_json::from_str(&json).unwrap();
        assert_eq!(v, deserialized);
    }

    #[test]
    fn test_schema_compatibility() {
        let compat = SchemaCompatibility::check(
            SchemaVersion::parse("1.0.0").unwrap(),
            SchemaVersion::parse("1.2.0").unwrap(),
        );
        assert!(compat.is_compatible());
        assert!(!compat.migration_required);
        assert_eq!(compat.breaking_changes, Vec::<String>::new());

        let compat = SchemaCompatibility::check(
            SchemaVersion::parse("1.0.0").unwrap(),
            SchemaVersion::parse("2.0.0").unwrap(),
        );
        assert!(!compat.is_compatible());
        assert!(compat.migration_required);
        assert_ne!(compat.breaking_changes, Vec::<String>::new());
    }

    #[test]
    fn test_versioned_trait() {
        struct TestData {
            version: SchemaVersion,
        }

        impl Versioned for TestData {
            fn schema_version(&self) -> SchemaVersion {
                self.version
            }
        }

        let data = TestData {
            version: SchemaVersion::parse("0.1.0").unwrap(),
        };
        assert!(data.is_compatible());
        assert!(data.migration_path().is_none());

        let data = TestData {
            version: SchemaVersion::parse("2.0.0").unwrap(),
        };
        assert!(!data.is_compatible());
        assert!(data.migration_path().is_some());
    }
}
