# Integrating mcore into a Maemstorm Utility

This guide explains how to use `mcore` as the foundation for a new Maemstorm utility.

## Quick Integration

### 1. Add Dependency

```toml
# Cargo.toml
[dependencies]
mcore = { path = "../mcore" }  # Or version from crates.io
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
```

### 2. Import Core Types

```rust
use mcore::{
    // Identifiers
    EntityId, RelationshipId, ObservationId, SourceId, EvidenceId, InvestigationId,
    // Intelligence
    Entity, EntityType, EntityBuilder,
    Relationship, RelationshipType, RelationshipBuilder,
    Observation, ObservationType, ObservationBuilder,
    Attribute, AttributeValue, AttributeBuilder,
    // Provenance
    Source, SourceType, SourceBuilder,
    Collection, CollectionMethod, CollectionBuilder,
    Confidence, ConfidenceLevel, ConfidenceBuilder,
    // Evidence
    EvidenceReference, EvidenceType, EvidenceBuilder,
    IntegrityHash, HashAlgorithm,
    // Serialization
    SchemaRegistry, SchemaVersion,
    // Utilities
    validate_entity, validate_source, validate_identifier,
    normalize_domain, normalize_email, normalize_string,
    // Errors
    Error, Result,
};
```

## Common Patterns

### Creating an Entity

```rust
fn create_domain_entity(name: &str, source_id: SourceId) -> Result<Entity> {
    Entity::builder()
        .entity_type(EntityType::Domain)
        .name(name)
        .source(source_id)
        .attribute(Attribute::new("discovered_by", "my_utility"))
        .build()
}
```

### Creating a Relationship

```rust
fn link_resolves_to(domain_id: EntityId, ip_id: EntityId, source_id: SourceId) -> Result<Relationship> {
    Relationship::builder()
        .relationship_type(RelationshipType::ResolvesTo)
        .source_entity_id(domain_id)
        .target_entity_id(ip_id)
        .source(source_id)
        .attribute(Attribute::new("record_type", "A"))
        .build()
}
```

### Recording an Observation

```rust
fn record_dns_observation(
    domain_id: EntityId,
    ip: &str,
    source_id: SourceId,
) -> Result<Observation> {
    Observation::builder()
        .observation_type(ObservationType::DnsResolution)
        .subject_entity_id(domain_id)
        .observed_value(serde_json::json!({
            "record_type": "A",
            "value": ip,
            "resolver": "8.8.8.8"
        }))
        .source_id(source_id)
        .confidence(Confidence::builder()
            .level(ConfidenceLevel::High)
            .rationale("Direct resolver response")
            .assessor("dns_module")
            .build()?)
        .build()
}
```

### Creating Evidence References

```rust
fn create_evidence_reference(
    file_path: &std::path::Path,
    original_name: &str,
    source_id: SourceId,
) -> Result<EvidenceReference> {
    // Compute hash
    let hash = mcore::evidence::integrity::compute_hash(file_path, HashAlgorithm::Sha256)?;

    // Get file size
    let size = file_path.metadata()?.len();

    // Determine media type (simplified)
    let media_type = mime_guess::from_path(file_path)
        .first_or_octet_stream()
        .to_string();

    EvidenceReference::builder()
        .evidence_type(EvidenceType::File)
        .original_filename(original_name)
        .size_bytes(size)
        .integrity_hash(hash)
        .source_id(source_id)
        .media_type(media_type)
        .storage_path(file_path.to_path_buf())
        .build()
}
```

### Validating Data

```rust
fn validate_intelligence_data(entity: &Entity, source: &Source) -> Result<()> {
    // Validate individual objects
    mcore::validate_entity(entity)?;
    mcore::validate_source(source)?;

    // Cross-validation
    for source_id in entity.source_ids() {
        if source_id != &source.id() {
            // Entity references unknown source
            // Handle as needed
        }
    }

    Ok(())
}
```

### Normalizing Input

```rust
fn normalize_user_input(input: &str) -> Vec<mcore::NormalizedValue> {
    mcore::normalize_chain(input, &[
        mcore::Normalization::Trim,
        mcore::Normalization::Lowercase,
        mcore::Normalization::CollapseWhitespace,
    ])
}

// Or specific normalizers
let domain = mcore::normalize_domain("  EXAMPLE.ORG.  ");
let email = mcore::normalize_email("User@EXAMPLE.ORG");
let url = mcore::normalize_url("HTTPS://EXAMPLE.ORG:443/PATH")?;
```

## Schema Registration

Register your utility's schemas for validation:

```rust
fn register_schemas(registry: &mut SchemaRegistry) {
    // Register core mcore schemas
    Entity::register_schema(registry);
    Relationship::register_schema(registry);
    Observation::register_schema(registry);
    Source::register_schema(registry);
    EvidenceReference::register_schema(registry);
    // ... etc.

    // Register utility-specific schemas
    registry.register(Schema::new(
        "my_utility_finding",
        SchemaVersion::new(1, 0, 0),
        my_finding_json_schema(),
    ));
}
```

## Version Compatibility

Check compatibility when importing data:

```rust
fn check_compatibility(
    registry: &SchemaRegistry,
    data_version: SchemaVersion,
    expected_version: SchemaVersion,
) -> Result<()> {
    let compat = registry.check_compatibility("entity", &data_version, &expected_version);

    if !compat.is_compatible() {
        if compat.migration_required() {
            // Run migration or reject
            return Err(Error::schema_version_mismatch(
                format!("Migration required: {:?}", compat.migration_steps())
            ));
        } else {
            return Err(Error::schema_version_mismatch(
                format!("Incompatible versions: data={}, expected={}", data_version, expected_version)
            ));
        }
    }

    Ok(())
}
```

## Serialization Best Practices

### Consistent Output

```rust
fn serialize_for_storage(entity: &Entity) -> Result<String> {
    // Pretty for debugging, compact for storage
    if cfg!(debug_assertions) {
        serde_json::to_string_pretty(entity)
    } else {
        serde_json::to_string(entity)
    }.map_err(Error::from)
}
```

### Deserialization with Validation

```rust
fn deserialize_and_validate(json: &str, registry: &SchemaRegistry) -> Result<Entity> {
    let entity: Entity = serde_json::from_str(json)?;
    registry.validate_latest("entity", &serde_json::to_value(&entity)?)?;
    validate_entity(&entity)?;
    Ok(entity)
}
```

## Error Handling

```rust
use mcore::Error;

fn handle_mcore_error(err: Error) {
    match err {
        Error::InvalidIdentifier(msg) => eprintln!("Bad ID: {}", msg),
        Error::InvalidEntity(msg) => eprintln!("Bad entity: {}", msg),
        Error::IntegrityMismatch { expected, actual } => {
            eprintln!("Hash mismatch! Expected: {}, Got: {}", expected, actual);
        }
        Error::SchemaVersionMismatch(msg) => eprintln!("Version mismatch: {}", msg),
        Error::Validation(msg) => eprintln!("Validation failed: {}", msg),
        _ => eprintln!("Error: {}", err),
    }
}
```

## Testing with mcore

### Unit Test Pattern

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use mcore::{EntityId, SourceId, Timestamp};

    #[test]
    fn test_my_utility_entity_creation() {
        let source_id = SourceId::new();
        let entity = create_domain_entity("test.example.org", source_id).unwrap();

        assert_eq!(entity.entity_type(), EntityType::Domain);
        assert_eq!(entity.name(), "test.example.org");
        assert!(entity.source_ids().contains(&source_id));
    }

    #[test]
    fn test_serialization_roundtrip() {
        let entity = create_domain_entity("test.example.org", SourceId::new()).unwrap();
        let json = serde_json::to_string(&entity).unwrap();
        let deserialized: Entity = serde_json::from_str(&json).unwrap();
        assert_eq!(entity, deserialized);
    }
}
```

### Property-Based Testing

```rust
#[cfg(test)]
mod proptests {
    use proptest::prelude::*;
    use mcore::normalize_domain;

    proptest! {
        #[test]
        fn normalize_domain_preserves_valid(domain in "[a-z0-9.-]+") {
            let result = normalize_domain(&domain);
            // Should not panic and should produce lowercase
            assert!(result.normalized().chars().all(|c| c.is_lowercase() || c.is_ascii_digit() || c == '.' || c == '-'));
        }
    }
}
```

## Common Pitfalls

### 1. Forgetting Source IDs

Always associate entities/observations with sources:

```rust
// ✓ Good
Entity::builder()
    .entity_type(EntityType::Domain)
    .name("example.org")
    .source(source_id)  // Required!
    .build()

// ✗ Bad - no provenance
Entity::builder()
    .entity_type(EntityType::Domain)
    .name("example.org")
    .build()
```

### 2. Ignoring Confidence

Always assess confidence for observations:

```rust
// ✓ Good - explicit confidence
Observation::builder()
    .observation_type(ObservationType::DnsResolution)
    .subject_entity_id(entity_id)
    .observed_value(json!({"ip": "1.2.3.4"}))
    .source_id(source_id)
    .confidence(Confidence::from_level(ConfidenceLevel::High))
    .build()

// ✗ Bad - no confidence assessment
Observation::builder()
    .observation_type(ObservationType::DnsResolution)
    .subject_entity_id(entity_id)
    .observed_value(json!({"ip": "1.2.3.4"}))
    .source_id(source_id)
    .build()
```

### 3. Mixing Identifier Types

Use the correct identifier type:

```rust
// ✓ Good
Relationship::builder()
    .source_entity_id(entity_id)  // EntityId
    .target_entity_id(other_entity_id)  // EntityId
    .build()

// ✗ Bad - compiler will catch this
Relationship::builder()
    .source_entity_id(source_id)  // SourceId - type error!
    .target_entity_id(entity_id)
    .build()
```

### 4. Not Verifying Evidence

Always verify integrity when accessing evidence:

```rust
// ✓ Good
if evidence.verify_file(&path)? {
    process_evidence(&path)?;
} else {
    return Err(Error::integrity_mismatch(...));
}

// ✗ Bad - assumes file hasn't changed
process_evidence(&path)?;
```

## Checklist for New Utilities

- [ ] Add `mcore` dependency
- [ ] Import required types
- [ ] Define utility-specific entity/relationship/observation types
- [ ] Implement source tracking for all collected data
- [ ] Add confidence assessments to observations
- [ ] Register schemas in `SchemaRegistry`
- [ ] Implement validation for utility-specific types
- [ ] Add normalization for user inputs
- [ ] Write unit tests for data model usage
- [ ] Write integration tests with other utilities
- [ ] Document data flow and provenance model
- [ ] Verify serialization round-trips
- [ ] Test schema version compatibility

## Example Utility Structure

```
my_utility/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── models/
│   │   ├── mod.rs
│   │   ├── finding.rs      // Utility-specific types using mcore
│   │   └── schema.rs       // Schema registration
│   ├── collector/
│   │   ├── mod.rs
│   │   └── source.rs       // Source creation
│   ├── analyzer/
│   │   ├── mod.rs
│   │   └── correlation.rs  // Entity correlation using mcore
│   └── output/
│       ├── mod.rs
│       └── serialize.rs    // Serialization with validation
├── tests/
│   ├── integration_tests.rs
│   └── proptests.rs
└── examples/
    └── basic_usage.rs
```

## Support

- [API Documentation](https://docs.rs/mcore)
- [Architecture Guide](architecture.md)
- [GitHub Issues](https://github.com/maelstorm/mcore/issues)