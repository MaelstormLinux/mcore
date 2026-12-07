//! Integration tests for mcore.
//!
//! Tests demonstrating multiple utilities sharing the same data models.

use mcore::{
    Attribute, AttributeValue, Collection, CollectionBuilder, CollectionMethod, Confidence,
    ConfidenceBuilder, ConfidenceLevel, Entity, EntityBuilder, EntityType, EvidenceBuilder,
    EvidenceReference, EvidenceType, HashAlgorithm, Identifier, IntegrityHash, Observation,
    ObservationBuilder, ObservationType, Relationship, RelationshipBuilder, RelationshipType,
    SchemaVersion, Source, SourceBuilder, SourceType, Timestamp, normalize_domain, normalize_email,
    normalize_string, validate_entity, validate_identifier, validate_source, validate_url,
};

#[test]
fn test_full_intelligence_workflow() {
    // Create a source
    let source = Source::builder()
        .source_type(SourceType::Web)
        .name("DNS API")
        .url_str("https://api.example.org/dns")
        .unwrap()
        .reliability(mcore::provenance::source::SourceReliability::High)
        .build()
        .unwrap();

    // Create an entity
    let entity = Entity::builder()
        .entity_type(EntityType::Domain)
        .name("example.org")
        .source(source.id())
        .attribute(Attribute::new(
            "registrar",
            AttributeValue::String("Example Registrar".to_string()),
        ))
        .attribute(Attribute::new(
            "created_date",
            AttributeValue::String("2020-01-01".to_string()),
        ))
        .build()
        .unwrap();

    // Create an observation
    let observation = Observation::builder()
        .observation_type(ObservationType::DnsResolution)
        .subject_entity_id(entity.id())
        .observed_value(serde_json::json!({
            "record_type": "A",
            "value": "192.0.2.1",
            "ttl": 300
        }))
        .source_id(source.id())
        .confidence(
            Confidence::builder()
                .level(ConfidenceLevel::High)
                .rationale("Direct API response")
                .assessor("dns_collector")
                .build()
                .unwrap(),
        )
        .build()
        .unwrap();

    // Create a collection record
    let collection = Collection::builder()
        .method(CollectionMethod::ApiQuery)
        .source_id(source.id())
        .collector("dns_collector")
        .collector_version("1.0.0")
        .parameter("query_type", AttributeValue::String("A".to_string()))
        .duration_ms(150)
        .build()
        .unwrap();

    // Verify relationships
    assert_eq!(observation.subject_entity_id(), entity.id());
    assert_eq!(observation.source_id(), source.id());
    assert_eq!(collection.source_id(), source.id());

    // Verify validation passes
    assert!(validate_entity(&entity).is_ok());
    assert!(validate_source(&source).is_ok());

    // Verify serialization round-trip
    let entity_json = serde_json::to_string(&entity).unwrap();
    let entity_deserialized: Entity = serde_json::from_str(&entity_json).unwrap();
    assert_eq!(entity, entity_deserialized);
}

#[test]
fn test_evidence_integrity_workflow() {
    // Create a temporary file with known content
    let mut temp_file = tempfile::NamedTempFile::new().unwrap();
    temp_file.write_all(b"Evidence file content").unwrap();
    temp_file.flush().unwrap();

    // Compute hash
    let hash =
        mcore::evidence::integrity::compute_hash(temp_file.path(), HashAlgorithm::Sha256).unwrap();

    // Create evidence reference
    let source = Source::builder()
        .source_type(SourceType::FileSystem)
        .name("Collected File")
        .build()
        .unwrap();

    let evidence = EvidenceReference::builder()
        .evidence_type(EvidenceType::File)
        .original_filename("evidence.txt")
        .size_bytes(temp_file.as_file().metadata().unwrap().len())
        .integrity_hash(hash)
        .source_id(source.id())
        .storage_path(temp_file.path().to_path_buf())
        .build()
        .unwrap();

    // Verify integrity
    let verified = evidence.verify_file(temp_file.path()).unwrap();
    assert!(verified);

    // Test with wrong hash
    let wrong_hash = IntegrityHash::new(HashAlgorithm::Sha256, "a".repeat(64)).unwrap();
    let wrong_evidence = EvidenceReference::builder()
        .evidence_type(EvidenceType::File)
        .original_filename("evidence.txt")
        .size_bytes(temp_file.as_file().metadata().unwrap().len())
        .integrity_hash(wrong_hash)
        .source_id(source.id())
        .build()
        .unwrap();

    let verified = wrong_evidence.verify_file(temp_file.path()).unwrap();
    assert!(!verified);
}

#[test]
fn test_cross_utility_data_sharing() {
    // Simulate mint (metadata analysis) creating an entity
    let mint_entity = Entity::builder()
        .entity_type(EntityType::Domain)
        .name("target.example.org")
        .attribute(Attribute::new(
            "tls_fingerprint",
            AttributeValue::String("abc123".to_string()),
        ))
        .build()
        .unwrap();

    // Simulate dart (domain intelligence) adding a relationship
    let dart_entity = Entity::builder()
        .entity_type(EntityType::IpAddress)
        .name("192.0.2.1")
        .build()
        .unwrap();

    let relationship = Relationship::builder()
        .relationship_type(RelationshipType::ResolvesTo)
        .source_entity_id(mint_entity.id())
        .target_entity_id(dart_entity.id())
        .build()
        .unwrap();

    // Simulate echo (entity correlation) creating an observation linking both
    let echo_observation = Observation::builder()
        .observation_type(ObservationType::DnsResolution)
        .subject_entity_id(mint_entity.id())
        .observed_value(serde_json::json!({
            "resolved_to": dart_entity.id().to_string(),
            "record_type": "A"
        }))
        .source_id(
            Source::builder()
                .source_type(SourceType::Tool)
                .name("echo_correlator")
                .build()
                .unwrap()
                .id(),
        )
        .build()
        .unwrap();

    // All utilities can work with the same data structures
    assert_eq!(relationship.source_entity_id(), mint_entity.id());
    assert_eq!(relationship.target_entity_id(), dart_entity.id());
    assert_eq!(echo_observation.subject_entity_id(), mint_entity.id());

    // Serialization compatibility
    let entity_json = serde_json::to_string(&mint_entity).unwrap();
    let _entity_deserialized: Entity = serde_json::from_str(&entity_json).unwrap();

    let rel_json = serde_json::to_string(&relationship).unwrap();
    let _rel_deserialized: Relationship = serde_json::from_str(&rel_json).unwrap();

    let obs_json = serde_json::to_string(&echo_observation).unwrap();
    let _obs_deserialized: Observation = serde_json::from_str(&obs_json).unwrap();
}

#[test]
fn test_provenance_chain() {
    // Original source
    let original_source = Source::builder()
        .source_type(SourceType::Web)
        .name("Original Website")
        .url_str("https://original.example.org")
        .unwrap()
        .build()
        .unwrap();

    // Collection from original source
    let collection = Collection::builder()
        .method(CollectionMethod::WebScraping)
        .source_id(original_source.id())
        .collector("web_scraper_v1")
        .build()
        .unwrap();

    // Entity created from collection
    let entity = Entity::builder()
        .entity_type(EntityType::Person)
        .name("John Doe")
        .source(original_source.id())
        .build()
        .unwrap();

    // Observation about the entity
    let observation = Observation::builder()
        .observation_type(ObservationType::HumanAssessment)
        .subject_entity_id(entity.id())
        .observed_value(serde_json::json!({"role": "CEO"}))
        .source_id(original_source.id())
        .build()
        .unwrap();

    // Confidence assessment
    let confidence = Confidence::builder()
        .level(ConfidenceLevel::Medium)
        .rationale("Single source, no corroboration")
        .assessor("analyst")
        .build()
        .unwrap();

    // Verify provenance chain
    assert_eq!(entity.source_ids()[0], original_source.id());
    assert_eq!(collection.source_id(), original_source.id());
    assert_eq!(observation.source_id(), original_source.id());
    assert_eq!(confidence.level(), ConfidenceLevel::Medium);
}

#[test]
fn test_schema_version_compatibility() {
    let v1 = SchemaVersion::new(1, 0, 0);
    let v2 = SchemaVersion::new(1, 2, 0);
    let v3 = SchemaVersion::new(2, 0, 0);

    // Same major version = compatible
    assert!(v1.is_compatible_with(&v2));
    assert!(v2.is_compatible_with(&v1));

    // Different major version = breaking change
    assert!(!v1.is_compatible_with(&v3));
    assert!(!v3.is_compatible_with(&v1));

    // Version ordering
    assert!(v1 < v2);
    assert!(v2 < v3);
}

#[test]
fn test_identifier_uniqueness() {
    let mut ids = std::collections::HashSet::new();

    // Generate 10000 identifiers of each type
    for _ in 0..10000 {
        ids.insert(EntityId::new().to_string());
        ids.insert(RelationshipId::new().to_string());
        ids.insert(ObservationId::new().to_string());
        ids.insert(SourceId::new().to_string());
        ids.insert(EvidenceId::new().to_string());
        ids.insert(InvestigationId::new().to_string());
    }

    // All should be unique (60,000 total)
    assert_eq!(ids.len(), 60000);
}

#[test]
fn test_validation_and_normalization() {
    // Test validation
    assert!(validate_identifier(&EntityId::new().to_string()).is_ok());
    assert!(validate_identifier("invalid").is_err());

    assert!(validate_url("https://example.org").is_ok());
    assert!(validate_url("not-a-url").is_err());

    // Test normalization
    let norm = normalize_domain("  EXAMPLE.ORG.  ");
    assert_eq!(norm.normalized(), "example.org");
    assert_eq!(norm.original(), "  EXAMPLE.ORG.  ");

    let norm = normalize_email("User@EXAMPLE.ORG");
    assert_eq!(norm.normalized(), "User@example.org");
}

#[test]
fn test_serialization_format_consistency() {
    // Test that all core types serialize with predictable formats
    let entity = Entity::builder()
        .entity_type(EntityType::Domain)
        .name("test.example.org")
        .build()
        .unwrap();

    let json = serde_json::to_string(&entity).unwrap();
    let value: serde_json::Value = serde_json::from_str(&json).unwrap();

    // Check required fields exist
    assert!(value.get("id").is_some());
    assert!(value.get("entity_type").is_some());
    assert!(value.get("name").is_some());
    assert!(value.get("created_at").is_some());
    assert!(value.get("updated_at").is_some());
    assert!(value.get("schema_version").is_some());

    // Check entity_type is string
    assert!(value["entity_type"].is_string());

    // Check timestamps are RFC3339 strings
    assert!(value["created_at"].is_string());
    assert!(value["updated_at"].is_string());

    // Check schema_version is string
    assert!(value["schema_version"].is_string());
}

#[test]
fn test_confidence_assessment_workflow() {
    // High confidence from multiple sources
    let high_conf = Confidence::builder()
        .level(ConfidenceLevel::High)
        .score(0.85)
        .rationale("Confirmed by 3 independent sources")
        .assessor("correlation_engine")
        .build()
        .unwrap();

    assert!(high_conf.is_consistent());
    assert_eq!(high_conf.level(), ConfidenceLevel::High);

    // Low confidence from single unreliable source
    let low_conf = Confidence::from_score(0.25).unwrap();
    assert_eq!(low_conf.level(), ConfidenceLevel::Low);

    // Inconsistent confidence (level doesn't match score)
    let inconsistent = Confidence::builder()
        .level(ConfidenceLevel::High)
        .score(0.3) // Actually low
        .build()
        .unwrap();
    assert!(!inconsistent.is_consistent());
}

#[test]
fn test_evidence_hash_algorithms() {
    let mut temp_file = tempfile::NamedTempFile::new().unwrap();
    temp_file.write_all(b"Test content for hashing").unwrap();
    temp_file.flush().unwrap();

    // Test SHA-256
    let sha256_hash =
        mcore::evidence::integrity::compute_hash(temp_file.path(), HashAlgorithm::Sha256).unwrap();
    assert_eq!(sha256_hash.algorithm(), HashAlgorithm::Sha256);
    assert_eq!(sha256_hash.value().len(), 32);
    assert_eq!(sha256_hash.to_hex().len(), 64);

    // Test SHA-512
    let sha512_hash =
        mcore::evidence::integrity::compute_hash(temp_file.path(), HashAlgorithm::Sha512).unwrap();
    assert_eq!(sha512_hash.algorithm(), HashAlgorithm::Sha512);
    assert_eq!(sha512_hash.value().len(), 64);
    assert_eq!(sha512_hash.to_hex().len(), 128);

    // Verify both work
    assert!(mcore::evidence::integrity::verify_integrity(temp_file.path(), &sha256_hash).unwrap());
    assert!(mcore::evidence::integrity::verify_integrity(temp_file.path(), &sha512_hash).unwrap());
}

#[test]
fn test_timestamp_operations() {
    let now = Timestamp::now();
    let later = now + std::time::Duration::from_secs(3600);
    let earlier = now - std::time::Duration::from_secs(3600);

    assert!(later > now);
    assert!(earlier < now);

    let duration = later.duration_since(&earlier);
    assert!(duration.as_secs() >= 7200);

    // Timestamp range
    let range = mcore::types::timestamps::TimestampRange::centered(
        now,
        std::time::Duration::from_secs(1800),
    );
    assert!(range.contains(&now));
    assert!(!range.contains(&later));
}

#[test]
fn test_attribute_value_types() {
    let attrs = vec![
        Attribute::new("string_attr", AttributeValue::String("value".to_string())),
        Attribute::new("int_attr", AttributeValue::Integer(42)),
        Attribute::new("float_attr", AttributeValue::Float(3.14)),
        Attribute::new("bool_attr", AttributeValue::Boolean(true)),
        Attribute::new(
            "array_attr",
            AttributeValue::Array(vec![AttributeValue::Integer(1), AttributeValue::Integer(2)]),
        ),
        Attribute::new("null_attr", AttributeValue::Null()),
    ];

    for attr in &attrs {
        // All should serialize
        let json = serde_json::to_string(attr).unwrap();
        let _deserialized: Attribute = serde_json::from_str(&json).unwrap();
    }

    // Test to_json
    let str_val = AttributeValue::String("test".to_string());
    assert_eq!(
        str_val.to_json(),
        serde_json::Value::String("test".to_string())
    );

    let int_val = AttributeValue::Integer(42);
    assert_eq!(int_val.to_json(), serde_json::Value::Number(42.into()));
}
