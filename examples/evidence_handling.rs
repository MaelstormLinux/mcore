//! Example: Evidence handling with mcore.
//!
//! Demonstrates creating evidence references, computing hashes,
//! and verifying file integrity.

use mcore::{
    Attribute, AttributeValue, Error, EvidenceBuilder, EvidenceReference, EvidenceType,
    HashAlgorithm, IntegrityHash, Result, Source, SourceType, Timestamp,
};
use std::io::Write;
use tempfile::NamedTempFile;

fn main() -> Result<()> {
    println!("=== Maemstorm Evidence Handling Example ===\n");

    // Create a source for the evidence
    let source = Source::builder()
        .source_type(SourceType::FileSystem)
        .name("Disk Image Acquisition")
        .attribute(Attribute::new(
            "acquisition_tool",
            AttributeValue::String("dd".to_string()),
        ))
        .attribute(Attribute::new(
            "acquisition_hash",
            AttributeValue::String("sha256".to_string()),
        ))
        .build()?;

    // Create a temporary file to simulate evidence
    let mut temp_file = NamedTempFile::new()?;
    let content = b"This is simulated evidence file content for hashing demonstration.";
    temp_file.write_all(content)?;
    temp_file.flush()?;

    println!("1. Computing file hash...");
    let hash = mcore::evidence::integrity::compute_hash(temp_file.path(), HashAlgorithm::Sha256)?;
    println!("   SHA-256: {}", hash.to_hex());

    // Also compute SHA-512
    let hash512 =
        mcore::evidence::integrity::compute_hash(temp_file.path(), HashAlgorithm::Sha512)?;
    println!("   SHA-512: {}", hash512.to_hex());

    // Create evidence reference
    println!("\n2. Creating evidence reference...");
    let evidence = EvidenceReference::builder()
        .evidence_type(EvidenceType::File)
        .original_filename("suspicious_document.pdf")
        .size_bytes(temp_file.as_file().metadata()?.len())
        .integrity_hash(hash)
        .source_id(source.id())
        .media_type("application/pdf")
        .description("Suspected malicious document collected from endpoint")
        .storage_path(temp_file.path().to_path_buf())
        .attribute(Attribute::new(
            "collection_method",
            AttributeValue::String("disk_acquisition".to_string()),
        ))
        .attribute(Attribute::new(
            "collector",
            AttributeValue::String("forensic_imager_v1".to_string()),
        ))
        .build()?;

    println!("   Evidence: {}", evidence);
    println!("   ID: {}", evidence.id());
    println!("   Type: {}", evidence.evidence_type());
    println!("   Size: {} bytes", evidence.size_bytes());
    println!(
        "   Hash: {} ({})",
        evidence.integrity_hash().algorithm(),
        evidence.integrity_hash().to_hex()
    );

    // Verify integrity
    println!("\n3. Verifying integrity...");
    let verified = evidence.verify_file(temp_file.path())?;
    if verified {
        println!("   ✓ Integrity verified - file matches hash");
    } else {
        println!("   ✗ Integrity check FAILED - file has been modified!");
    }

    // Test with wrong hash
    println!("\n4. Testing with incorrect hash...");
    let wrong_hash = IntegrityHash::new(HashAlgorithm::Sha256, "a".repeat(64))?;
    let wrong_evidence = EvidenceReference::builder()
        .evidence_type(EvidenceType::File)
        .original_filename("suspicious_document.pdf")
        .size_bytes(temp_file.as_file().metadata()?.len())
        .integrity_hash(wrong_hash)
        .source_id(source.id())
        .build()?;

    let verified = wrong_evidence.verify_file(temp_file.path())?;
    if !verified {
        println!("   ✓ Correctly detected hash mismatch");
    }

    // Test in-memory hashing
    println!("\n5. In-memory hashing...");
    let data = b"Important data to hash in memory";
    let mem_hash = mcore::evidence::integrity::hash_bytes(data, HashAlgorithm::Sha256);
    println!("   Data: {:?}", std::str::from_utf8(data).unwrap());
    println!("   Hash: {}", mem_hash.to_hex());

    // Verify the in-memory hash
    let verified = mcore::evidence::integrity::verify_integrity(
        tempfile::NamedTempFile::new()?.path(), // This won't match
        &mem_hash,
    )?;
    // We can't easily test this without writing to file, so just show the hash
    println!("   Hash computed successfully");

    // Serialization
    println!("\n6. Serializing evidence reference...");
    let json = serde_json::to_string_pretty(&evidence)?;
    println!("   JSON (truncated):");
    for line in json.lines().take(20) {
        println!("     {}", line);
    }
    println!("     ...");

    // Deserialize
    let deserialized: EvidenceReference = serde_json::from_str(&json)?;
    assert_eq!(evidence, deserialized);
    println!("\n   Round-trip successful!");

    println!("\n=== Evidence example completed ===");
    Ok(())
}
