# mcore Error Handling

This document describes the error handling strategy and error types in `mcore`.

## Error Type Hierarchy

All errors in `mcore` use the unified `Error` enum:

```rust
pub enum Error {
    InvalidIdentifier(String),
    InvalidTimestamp(String),
    InvalidUrl(String),
    InvalidEntity(String),
    InvalidRelationship(String),
    InvalidObservation(String),
    InvalidAttribute(String),
    InvalidSource(String),
    InvalidCollection(String),
    InvalidConfidence(String),
    InvalidEvidence(String),
    IntegrityMismatch { expected: String, actual: String },
    Io(std::io::Error),
    Serialization(serde_json::Error),
    SchemaValidation(String),
    SchemaVersionMismatch(String),
    UnsupportedSchemaVersion(String),
    Validation(String),
    UrlParse(url::ParseError),
    UuidParse(uuid::Error),
    TimeParse(time::error::Parse),
    ChronoParse(chrono::ParseError),
    Other(String),
}
```

## Error Categories

### 1. Validation Errors

Rejected input data with clear messages:

| Variant | When Raised |
|---------|-------------|
| `InvalidIdentifier` | Malformed or wrong prefix |
| `InvalidTimestamp` | Not RFC3339 |
| `InvalidUrl` | Unparseable URL |
| `InvalidEntity` | Missing required fields, invalid type-specific data |
| `InvalidRelationship` | Missing fields, same source/target |
| `InvalidObservation` | Missing fields, invalid observed value |
| `InvalidAttribute` | Missing key/value |
| `InvalidSource` | Missing fields, invalid URL |
| `InvalidCollection` | Missing fields |
| `InvalidConfidence` | Score out of range |
| `InvalidEvidence` | Missing fields, hash length mismatch |

### 2. Integrity Errors

```rust
IntegrityMismatch { expected: "abc...", actual: "def..." }
```

Raised when `verify_integrity()` detects file modification.

### 3. I/O Errors

Wraps `std::io::Error` for file operations.

### 4. Serialization Errors

Wraps `serde_json::Error` for JSON (de)serialization.

### 5. Schema Errors

| Variant | When Raised |
|---------|-------------|
| `SchemaValidation` | Data fails schema validation |
| `SchemaVersionMismatch` | Data version incompatible with expected |
| `UnsupportedSchemaVersion` | Version not in supported range |

### 6. Parsing Errors

Wraps parsing errors from dependencies:
- `UrlParse` — `url::ParseError`
- `UuidParse` — `uuid::Error`
- `TimeParse` — `time::error::Parse`
- `ChronoParse` — `chrono::ParseError`

### 7. Generic Errors

`Validation(String)` — From `validator` crate
`Other(String)` — Catch-all for unexpected errors

## Result Type

```rust
pub type Result<T> = std::result::Result<T, Error>;
```

All fallible functions return `Result<T>`.

## Error Construction

Helper methods for ergonomic error creation:

```rust
Error::invalid_identifier("empty identifier")
Error::invalid_timestamp("not RFC3339")
Error::invalid_url("not a URL")
Error::invalid_entity("name required")
Error::invalid_relationship("source == target")
Error::invalid_observation("value required")
Error::invalid_attribute("key required")
Error::invalid_source("name required")
Error::invalid_collection("method required")
Error::invalid_confidence("score out of range")
Error::invalid_evidence("hash required")
Error::schema_validation("missing field 'id'")
Error::schema_version_mismatch("major version 1 vs 2")
Error::unsupported_schema_version("version 3.0.0 not supported")
Error::validation("custom validation failed")
Error::other("unexpected condition")
```

## Error Handling Patterns

### Pattern 1: Propagate with `?`

```rust
fn process_entity(json: &str) -> Result<Entity> {
    let entity: Entity = serde_json::from_str(json)?;  // Serialization error
    validate_entity(&entity)?;  // Validation error
    Ok(entity)
}
```

### Pattern 2: Match for Specific Handling

```rust
match process_entity(json) {
    Ok(entity) => { /* success */ }
    Err(Error::InvalidEntity(msg)) => {
        eprintln!("Bad entity: {}", msg);
    }
    Err(Error::IntegrityMismatch { expected, actual }) => {
        eprintln!("Hash mismatch! Expected: {}, Got: {}", expected, actual);
    }
    Err(Error::SchemaVersionMismatch(msg)) => {
        eprintln!("Version mismatch: {}", msg);
        // Attempt migration
    }
    Err(e) => eprintln!("Error: {}", e),
}
```

### Pattern 3: Convert to String for Logging

```rust
fn log_error(err: &Error) {
    tracing::error!(error = %err, "Operation failed");
}
```

### Pattern 4: User-Friendly Messages

```rust
fn user_message(err: &Error) -> String {
    match err {
        Error::InvalidIdentifier(_) => "Invalid identifier format".to_string(),
        Error::InvalidUrl(_) => "Invalid URL".to_string(),
        Error::IntegrityMismatch { .. } => "File has been modified".to_string(),
        Error::SchemaVersionMismatch(_) => "Data format version mismatch".to_string(),
        _ => "An error occurred".to_string(),
    }
}
```

## From Implementations

Automatic conversions from common error types:

```rust
impl From<std::io::Error> for Error { ... }
impl From<serde_json::Error> for Error { ... }
impl From<url::ParseError> for Error { ... }
impl From<uuid::Error> for Error { ... }
impl From<time::error::Parse> for Error { ... }
impl From<chrono::ParseError> for Error { ... }
impl From<fmt::Error> for Error { ... }
impl From<validator::ValidationErrors> for Error { ... }
```

## Best Practices

### 1. Use Specific Errors

```rust
// ✓ Good - specific error type
if name.is_empty() {
    return Err(Error::invalid_entity("name cannot be empty"));
}

// ✗ Bad - generic error
if name.is_empty() {
    return Err(Error::other("bad entity"));
}
```

### 2. Include Context

```rust
// ✓ Good - includes what went wrong
Err(Error::invalid_entity(format!(
    "entity {} missing required attribute 'registrar'",
    entity.id()
)))

// ✗ Bad - no context
Err(Error::invalid_entity("missing attribute"))
```

### 3. Don't Use `unwrap()` in Production

```rust
// ✓ Good - proper error handling
let hash = compute_hash(&path, HashAlgorithm::Sha256)?;
let evidence = EvidenceReference::builder()
    .integrity_hash(hash)
    // ...
    .build()?;

// ✗ Bad - panics on error
let hash = compute_hash(&path, HashAlgorithm::Sha256).unwrap();
```

### 4. Handle Integrity Mismatches Explicitly

```rust
match evidence.verify_file(&path) {
    Ok(true) => { /* process */ }
    Ok(false) => {
        return Err(Error::integrity_mismatch(
            evidence.integrity_hash().to_hex(),
            compute_hash(&path, HashAlgorithm::Sha256)?.to_hex()
        ));
    }
    Err(e) => return Err(e),
}
```

### 5. Validate Early

```rust
fn handle_request(json: &str) -> Result<Response> {
    // Validate at boundary
    let entity: Entity = serde_json::from_str(json)?;
    validate_entity(&entity)?;  // Fail fast
    
    // Process with valid data
    process(entity)
}
```

## Testing Errors

```rust
#[test]
fn test_error_messages() {
    let err = Error::invalid_identifier("test");
    assert!(err.to_string().contains("invalid identifier"));

    let err = Error::IntegrityMismatch {
        expected: "abc".to_string(),
        actual: "def".to_string(),
    };
    assert!(err.to_string().contains("abc"));
    assert!(err.to_string().contains("def"));
}

#[test]
fn test_error_from_io() {
    let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
    let err: Error = io_err.into();
    assert!(matches!(err, Error::Io(_)));
}
```

## Error Codes (Future)

For programmatic handling, consider adding error codes:

```rust
impl Error {
    pub fn code(&self) -> &'static str {
        match self {
            Error::InvalidIdentifier(_) => "INVALID_IDENTIFIER",
            Error::InvalidTimestamp(_) => "INVALID_TIMESTAMP",
            Error::IntegrityMismatch { .. } => "INTEGRITY_MISMATCH",
            // ...
        }
    }
}
```

This enables structured error handling in APIs and GUIs.