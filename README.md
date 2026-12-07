<!-- cargo-rdme start -->

# Maelstorm Core (mcore)

[![Crates.io](https://img.shields.io/crates/v/mcore?style=flat&color=1e1e1e&logo=rust&logoColor=white)](https://crates.io/crates/mcore)
[![Documentation](https://img.shields.io/docs.rs/mcore?style=flat&color=1e1e1e&logo=rust&logoColor=white)](https://docs.rs/mcore)
[![License](https://img.shields.io/crates/l/mcore?style=flat&color=1e1e1e&logo=opensourceinitiative&logoColor=white)](https://github.com/MaelstormLinux/mcore/blob/main/LICENSE)
[![Rust](https://img.shields.io/badge/rust-2024-1e1e1e?style=flat&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Build Status](https://img.shields.io/github/actions/workflow/status/MaelstormLinux/mcore/CI.yml?branch=main&style=flat&color=1e1e1e&logo=githubactions&logoColor=white)](https://github.com/MaelstormLinux/mcore/actions)
[![Coverage](https://img.shields.io/codecov/c/github/MaelstormLinux/mcore?style=flat&color=1e1e1e&logo=codecov&logoColor=white)](https://codecov.io/gh/MaelstormLinux/mcore)
[![Dependency Status](https://img.shields.io/deps.rs/repo/github/MaelstormLinux/mcore?style=flat&color=1e1e1e&logo=rust&logoColor=white)](https://deps.rs/repo/github/MaelstormLinux/mcore)
[![MSRV](https://img.shields.io/badge/MSRV-1.85.0-1e1e1e?style=flat&logo=rust&logoColor=white)](https://github.com/MaelstormLinux/mcore/blob/main/rust-toolchain.toml)

[![API Documentation](https://img.shields.io/docs.rs/mcore?style=flat&color=1e1e1e&logo=rust&logoColor=white)](https://docs.rs/mcore)
[![Changelog](https://img.shields.io/badge/changelog-CHANGELOG.md-1e1e1e?style=flat&logo=git&logoColor=white)](https://github.com/MaelstormLinux/mcore/blob/main/CHANGELOG.md)
[![Contributing](https://img.shields.io/badge/contributing-guide-1e1e1e?style=flat&logo=github&logoColor=white)](https://github.com/MaelstormLinux/mcore/blob/main/CONTRIBUTING.md)

---

**Maelstorm Core** (`mcore`) is the **foundational shared Rust library** for the [Maelstorm](https://github.com/MaelstormLinux) intelligence ecosystem — an independent, open-source **Arch-based** Linux distribution focused on professional OSINT, digital investigations, intelligence analysis, and evidence management.

It provides **common data structures, identifiers, provenance tracking, evidence integrity primitives, serialization, and validation utilities** used by all Maelstorm utilities.

## Why mcore?

Building professional intelligence tools requires a solid foundation that handles the hard problems correctly:

- **Provenance is non-negotiable** — Every piece of intelligence must carry its origin. mcore bakes provenance into the data model, not as an afterthought.
- **Evidence integrity is critical** — Cryptographic verification of evidence files is built-in with SHA-256/SHA-512.
- **Type safety prevents disasters** — Strongly-typed identifiers prevent mixing up entities, relationships, and evidence at compile time.
- **Schema evolution without breaking** — Explicit SemVer with compatibility checks means utilities can evolve independently.
- **Zero runtime dependencies** — No database, no GUI, no networking. Pure Rust data structures that work anywhere.

## The Maelstorm Ecosystem

| Utility | Purpose | Status |
|---------|---------|--------|
| **mint** | Metadata analysis | 🚧 Planned |
| **dart** | Domain intelligence | 🚧 Planned |
| **echo** | Entity correlation | 🚧 Planned |
| **tide** | Timeline analysis | 🚧 Planned |
| **sift** | Source verification | 🚧 Planned |
| **vera** | Evidence management | 🚧 Planned |
| **osir** | Investigation workspace | 🚧 Planned |

All utilities share `mcore` — enabling seamless data exchange and correlation across the entire investigation workflow.

## Quick Start

Add to your `Cargo.toml`:

```toml
[dependencies]
mcore = "0.1"
```

Or with `cargo add`:

```bash
cargo add mcore
```

### Minimal Example

```rust
use mcore::{
    Entity, EntityType, EntityBuilder,
    Source, SourceType, SourceBuilder,
    Observation, ObservationType, ObservationBuilder,
    Confidence, ConfidenceLevel, ConfidenceBuilder,
    Attribute, AttributeValue,
    Error, Result,
};

fn main() -> Result<()> {
    // 1. Create a source (where information comes from)
    let source = Source::builder()
        .source_type(SourceType::Web)
        .name("DNS API")
        .url_str("https://api.example.org")?
        .build()?;

    // 2. Create an entity
    let entity = Entity::builder()
        .entity_type(EntityType::Domain)
        .name("example.org")
        .source(*source.id())
        .attribute(Attribute::new("registrar", AttributeValue::String("Example Registrar Inc.".to_string())))
        .build()?;

    // 3. Create an observation with confidence
    let observation = Observation::builder()
        .observation_type(ObservationType::DnsResolution)
        .subject_entity_id(*entity.id())
        .observed_value_raw(serde_json::json!({"ip": "192.0.2.1"}))
        .source_id(*source.id())
        .confidence(Confidence::builder()
            .level(ConfidenceLevel::High)
            .rationale("Authoritative DNS response")
            .assessor("dns_collector")
            .build()?)
        .build()?;

    println!("Created entity: {}", entity);
    println!("Observation: {}", observation);
    println!("Confidence: {}", observation.confidence().unwrap());

    Ok(())
}
```

Run it:

```bash
cargo run --example basic_usage
```

## Core Features

### Strongly-Typed Identifiers
Type-safe UUID v7 (timestamp-ordered) identifiers with prefixes preventing mix-ups:

```rust
let entity_id = EntityId::new();           // ent_018f2e3a-...
let relationship_id = RelationshipId::new(); // rel_018f2e3a-...
let observation_id = ObservationId::new();   // obs_018f2e3a-...
let source_id = SourceId::new();             // src_018f2e3a-...
let evidence_id = EvidenceId::new();         // evd_018f2e3a-...
let investigation_id = InvestigationId::new(); // inv_018f2e3a-...
let collection_id = CollectionId::new();     // col_018f2e3a-...
```

### Intelligence Data Model
Rich, extensible data structures with builder patterns:

- **Entities** — Domain, IP, Person, Organization, Certificate, Vulnerability, Malware, ThreatActor, Campaign, Infrastructure, Custom
- **Relationships** — Directed graph edges with semantic types (resolves_to, belongs_to_asn, works_for, etc.)
- **Observations** — Atomic collected facts with JSON values and optional confidence
- **Attributes** — Typed key-value metadata (String, Integer, Float, Boolean, Array, Object, Timestamp, Null)

### Provenance System
Three-layer origin tracking:

```
Source (where) → Collection (how) → Confidence (how credible)
```

- **Source** — Web, Document, Human, Tool, API, Database, Email, etc. with reliability assessment
- **Collection** — Method (API query, DNS query, web scraping, etc.), collector tool/version, parameters
- **Confidence** — Level (VeryLow/Low/Medium/High/VeryHigh) + numeric score (0.0-1.0) + rationale

### Evidence Integrity
Cryptographic hashing with file verification:

```rust
let hash = compute_hash(&path, HashAlgorithm::Sha256)?;
let evidence = EvidenceReference::builder()
    .evidence_type(EvidenceType::File)
    .original_filename("sample.exe")
    .size_bytes(file_size)
    .integrity_hash(hash)
    .source_id(source_id)
    .build()?;

// Verify later
let verified = evidence.verify_file(&path)?;
```

### Schema Versioning & Compatibility
Explicit SemVer with automated compatibility checking:

```rust
let compat = registry.check_compatibility("entity", &data_version, &expected_version);
if !compat.is_compatible() {
    // Migration required
}
```

### Validation & Normalization
Reusable primitives that preserve original values:

```rust
validate_entity(&entity)?;
validate_url("https://example.org")?;

let norm = normalize_domain("  EXAMPLE.ORG.  ");
// norm.original() == "  EXAMPLE.ORG.  "
// norm.normalized() == "example.org"
```

## Architecture

```
mcore/
├── error.rs              # Unified error handling
├── types/                # Foundational type system
│   ├── identifiers.rs    # Strongly-typed UUID identifiers
│   ├── timestamps.rs     # RFC3339 timestamps with ranges
│   └── version.rs        # Semantic versioning for schemas
├── intelligence/         # Intelligence data model
│   ├── entity.rs         # Entity nodes in the graph
│   ├── relationship.rs   # Directed graph edges
│   ├── observation.rs    # Collected data points
│   └── attribute.rs      # Flexible key-value metadata
├── provenance/           # Origin tracking
│   ├── source.rs         # Information sources
│   ├── collection.rs     # Collection events
│   └── confidence.rs     # Credibility assessments
├── evidence/             # Evidence integrity
│   ├── reference.rs      # Evidence metadata
│   └── integrity.rs      # Hashing & verification
├── serialization/        # Data interchange
│   └── schema.rs         # Schema registry & validation
└── utilities/            # Helper functions
    ├── validation.rs     # Input validation
    └── normalization.rs  # Value normalization
```

## Design Principles

1. **No GUI dependencies** — Pure library, no graphical interface coupling
2. **No database dependencies** — Persistence belongs to `mstore`
3. **No networking** — No scraping or API clients
4. **No app logic** — Domain models only, no business logic
5. **Stable interfaces** — Semantic versioning for all public APIs
6. **No global state** — Thread-safe, stateless design
7. **Reusable outside Maelstorm** — General-purpose intelligence primitives

## Documentation

- [API Documentation](https://docs.rs/mcore)
- [Architecture Guide](docs/architecture.md)
- [Integration Guide](docs/integration.md)
- [Serialization Format](docs/serialization.md)
- [Error Handling](docs/errors.md)

## Examples

```bash
# Basic usage
cargo run --example basic_usage

# Evidence handling
cargo run --example evidence_handling
```

See `examples/` for more.

## Installation

Requires Rust 1.85+ (2024 edition).

```toml
[dependencies]
mcore = "0.1"
```

## License

Licensed under either of:

- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)

at your option.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

## Code of Conduct

See [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).

## Support

- [GitHub Issues](https://github.com/MaelstormLinux/mcore/issues)
- [GitHub Discussions](https://github.com/MaelstormLinux/mcore/discussions)

## Related Projects

- [mstore](https://github.com/MaelstormLinux/mstore) — Persistence layer
- [mconfig](https://github.com/MaelstormLinux/mconfig) — Configuration management
- [mlog](https://github.com/MaelstormLinux/mlog) — Logging infrastructure
- [mapi](https://github.com/MaelstormLinux/mapi) — External interfaces

---

*Part of the [Maelstorm](https://github.com/MaelstormLinux) intelligence ecosystem.*

<!-- cargo-rdme end -->#   m c o r e  
 #   m c o r e  
 