//! Example: Basic Maemstorm utility using mcore.
//!
//! This example demonstrates how to use mcore to build a simple
//! intelligence utility that creates entities, relationships, and observations.

use mcore::{
    Attribute, AttributeValue, Collection, CollectionBuilder, CollectionMethod, Confidence,
    ConfidenceBuilder, ConfidenceLevel, Entity, EntityBuilder, EntityType, Error, EvidenceBuilder,
    EvidenceReference, EvidenceType, HashAlgorithm, IntegrityHash, Observation, ObservationBuilder,
    ObservationType, Relationship, RelationshipBuilder, RelationshipType, Result, SchemaVersion,
    Source, SourceBuilder, SourceReliability, SourceType, Timestamp, normalize_domain,
    validate_entity, validate_source, validate_url,
};

fn main() -> Result<()> {
    println!("=== Maemstorm Core Example ===\n");

    // 1. Create a source (where information comes from)
    println!("1. Creating source...");
    let source = Source::builder()
        .source_type(SourceType::Web)
        .name("DNS API")
        .url_str("https://api.example.org")?
        .reliability(SourceReliability::High)
        .build()?;
    println!("   Source: {} (ID: {})", source.name(), source.id());

    // 2. Create an entity (domain)
    println!("\n2. Creating entity...");
    let domain_entity = Entity::builder()
        .entity_type(EntityType::Domain)
        .name("example.org")
        .description("Target domain for analysis")
        .source(*source.id())
        .attribute(Attribute::new(
            "registrar",
            AttributeValue::String("Example Registrar Inc.".to_string()),
        ))
        .attribute(Attribute::new(
            "created",
            AttributeValue::String("2020-01-15".to_string()),
        ))
        .build()?;
    println!(
        "   Entity: {} ({}) [ID: {}]",
        domain_entity.name(),
        domain_entity.entity_type(),
        domain_entity.id()
    );

    // 3. Create another entity (IP address)
    println!("\n3. Creating related entity...");
    let ip_entity = Entity::builder()
        .entity_type(EntityType::IpAddress)
        .name("192.0.2.1")
        .source(*source.id())
        .attribute(Attribute::new("asn", AttributeValue::Integer(64500)))
        .attribute(Attribute::new(
            "country",
            AttributeValue::String("US".to_string()),
        ))
        .build()?;
    println!(
        "   Entity: {} ({}) [ID: {}]",
        ip_entity.name(),
        ip_entity.entity_type(),
        ip_entity.id()
    );

    // 4. Create a relationship between them
    println!("\n4. Creating relationship...");
    let relationship = Relationship::builder()
        .relationship_type(RelationshipType::ResolvesTo)
        .source_entity_id(*domain_entity.id())
        .target_entity_id(*ip_entity.id())
        .source(*source.id())
        .attribute(Attribute::new(
            "record_type",
            AttributeValue::String("A".to_string()),
        ))
        .attribute(Attribute::new("ttl", AttributeValue::Integer(300)))
        .build()?;
    println!(
        "   Relationship: {} --{}--> {}",
        relationship.source_entity_id(),
        relationship.relationship_type(),
        relationship.target_entity_id()
    );

    // 5. Create an observation (DNS resolution event)
    println!("\n5. Creating observation...");
    let observation = Observation::builder()
        .observation_type(ObservationType::DnsResolution)
        .subject_entity_id(*domain_entity.id())
        .observed_value_raw(serde_json::json!({
            "query": "example.org",
            "record_type": "A",
            "answers": ["192.0.2.1"],
            "ttl": 300
        }))
        .source_id(*source.id())
        .confidence(
            Confidence::builder()
                .level(ConfidenceLevel::High)
                .score(0.95)
                .rationale("Authoritative DNS response")
                .assessor("dns_collector")
                .build()?,
        )
        .build()?;
    println!(
        "   Observation: {} on {}",
        observation.observation_type(),
        observation.subject_entity_id()
    );
    if let Some(conf) = observation.confidence() {
        println!("   Confidence: {}", conf);
    }

    // 6. Create a collection record
    println!("\n6. Creating collection record...");
    let collection = Collection::builder()
        .method(CollectionMethod::ApiQuery)
        .source_id(*source.id())
        .collector("dns_collector")
        .collector_version("1.2.0")
        .parameter("query_type", AttributeValue::String("A".to_string()))
        .parameter("recursive", AttributeValue::Boolean(false))
        .duration_ms(245)
        .build()?;
    println!(
        "   Collection: {} from {} [took {}ms]",
        collection.method(),
        collection.source_id(),
        collection.duration_ms().unwrap_or(0)
    );

    // 7. Demonstrate validation
    println!("\n7. Validating data...");
    validate_entity(&domain_entity).map_err(|e| Error::validation(e.to_string()))?;
    validate_entity(&ip_entity).map_err(|e| Error::validation(e.to_string()))?;
    validate_source(&source).map_err(|e| Error::validation(e.to_string()))?;
    println!("   All validations passed!");

    // 8. Demonstrate normalization
    println!("\n8. Normalizing values...");
    let norm_domain = normalize_domain("  EXAMPLE.ORG.  ");
    println!(
        "   Domain: '{}' -> '{}'",
        norm_domain.original(),
        norm_domain.normalized()
    );

    // 9. Serialize to JSON
    println!("\n9. Serializing to JSON...");
    let entity_json = serde_json::to_string_pretty(&domain_entity)?;
    println!("   Entity JSON (truncated):");
    for line in entity_json.lines().take(15) {
        println!("     {}", line);
    }
    println!("     ...");

    // 10. Deserialize back
    println!("\n10. Deserializing from JSON...");
    let deserialized: Entity = serde_json::from_str(&entity_json)?;
    assert_eq!(domain_entity, deserialized);
    println!("   Round-trip successful!");

    println!("\n=== Example completed successfully ===");
    Ok(())
}
