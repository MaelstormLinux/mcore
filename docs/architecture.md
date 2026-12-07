# mcore Architecture

This document describes the architectural design of `mcore`, the foundational shared library for the Maemstorm intelligence ecosystem.

## Design Goals

1. **Interoperability** — Enable multiple Maemstorm utilities to share data structures seamlessly
2. **Provenance-Centric** — Every piece of information tracks its origin
3. **Evidence Integrity** — Cryptographic verification of evidence files
4. **Extensibility** — Support new entity/relationship/observation types without breaking changes
5. **Stability** — Semantic versioning with clear compatibility guarantees
6. **Minimal Dependencies** — Well-maintained, established crates only

## Module Architecture

```
mcore/
├── error.rs              # Unified error handling
├── types/                # Foundational type system
│   ├── identifiers.rs    # Strongly-typed UUID identifiers
│   ├── timestamps.rs     # Time handling with RFC3339
│   └── version.rs        # Schema versioning (SemVer)
├── intelligence/         # Intelligence data model
│   ├── entity.rs         # Entity nodes in the graph
│   ├── relationship.rs   # Directed graph edges
│   ├── observation.rs    # Collected data points
│   └── attribute.rs      # Flexible key-value metadata
├── provenance/           # Origin tracking
│   ├── source.rs         # Information sources
│   ├── collection.rs     # How data was collected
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

## Core Design Decisions

### 1. Strongly-Typed Identifiers

All identifiers use prefixed UUID v7 (timestamp-ordered):
- `ent_` — Entity
- `rel_` — Relationship
- `obs_` — Observation
- `src_` — Source
- `evd_` — Evidence
- `inv_` — Investigation

Benefits:
- Type safety prevents mixing identifier types
- Timestamp ordering enables efficient sorting
- Prefix enables log parsing and debugging
- UUID v7 provides better index locality than v4

### 2. Intelligence Data Model

**Entity** — Primary graph node with:
- Unique ID (`EntityId`)
- Type classification (`EntityType`)
- Display name
- Attributes (`IndexMap<String, Attribute>`)
- Source references
- Timestamps (created/updated)

**Relationship** — Directed graph edge with:
- Unique ID (`RelationshipId`)
- Type (`RelationshipType`)
- Source entity ID
- Target entity ID
- Supporting observations
- Source references
- Bidirectional awareness for symmetric types

**Observation** — Atomic collected fact with:
- Unique ID (`ObservationId`)
- Type (`ObservationType`)
- Subject entity
- Observed value (JSON)
- Source reference
- Collection timestamp
- Optional confidence

**Attribute** — Flexible metadata with:
- Key/value (typed: String, Integer, Float, Boolean, Array, Object, Timestamp, Null)
- Description
- Source references
- Derived flag

### 3. Provenance Model

Three-layer provenance system:

```
Source (where) → Collection (how) → Confidence (how credible)
```

**Source** — Origin of information:
- Type classification (Web, Document, Human, Tool, API, etc.)
- Reliability assessment (High/Medium/Unknown/Low)
- Original URL
- Attributes

**Collection** — Event of gathering:
- Method (ApiQuery, WebScraping, DnsQuery, etc.)
- Collector tool/version
- Parameters
- Success/failure status
- Duration

**Confidence** — Credibility assessment:
- Level (VeryLow/Low/Medium/High/VeryHigh)
- Numeric score (0.0-1.0)
- Rationale
- Assessor
- Consistency check (score matches level)

### 4. Evidence Integrity

Content-addressable evidence references:
- SHA-256 or SHA-512 hashing of file contents
- Original filename, media type, size
- Collection timestamp
- Source reference
- Storage path
- Verification function

### 5. Schema Versioning

Explicit SemVer for all serialized data:
- `SchemaVersion` type with parsing, comparison, compatibility
- `Versioned` trait for data structures
- `SchemaRegistry` for validation and migration tracking
- `SchemaCompatibility` for automated checks

### 6. Validation & Normalization

- **Validation**: Rejects invalid data with clear errors
- **Normalization**: Transforms values while preserving originals via `NormalizedValue`
- **Chain normalization**: Apply multiple normalizations in sequence

## Data Flow

```
External Input
      │
      ▼
┌─────────────┐
│  Source     │ ──► SourceReliability (High/Med/Unknown/Low)
└─────────────┘
      │
      ▼
┌─────────────┐
│ Collection  │ ──► CollectionMethod, Collector, Params, Success
└─────────────┘
      │
      ▼
┌──────────────────┐
│ Observation      │ ──► ObservedValue (JSON), Confidence
└──────────────────┘
      │
      ▼
┌──────────────────┐     ┌──────────────────┐
│ Entity           │◄────│ Relationship     │
│ (Node)           │     │ (Edge)           │
└──────────────────┘     └──────────────────┘
      │                         │
      └───────────┬─────────────┘
                  ▼
        ┌──────────────────┐
        │ Intelligence     │
        │ Graph            │
        └──────────────────┘
```

## Serialization Format

All types use consistent JSON serialization:

```json
{
  "id": "ent_018f2e3a-7b4c-7c8a-8d9e-0f1a2b3c4d5e",
  "entity_type": "domain",
  "name": "example.org",
  "description": "Target domain",
  "attributes": {
    "registrar": {
      "key": "registrar",
      "value": {"type": "string", "value": "Example Registrar"},
      "source_ids": ["src_..."],
      "derived": false
    }
  },
  "source_ids": ["src_018f2e3a-7b4c-7c8a-8d9e-0f1a2b3c4d5e"],
  "created_at": "2024-01-15T10:30:00Z",
  "updated_at": "2024-01-15T10:30:00Z",
  "schema_version": "0.1.0"
}
```

Key conventions:
- Identifiers serialized as prefixed strings
- Timestamps as RFC3339 strings
- Schema version as SemVer string
- Attribute values as tagged JSON (`{"type": "...", "value": ...}`)
- Enum variants as snake_case strings

## Error Handling

Unified `Error` enum with:
- Typed variants for each domain (InvalidIdentifier, InvalidEntity, etc.)
- `IntegrityMismatch` with expected/actual values
- `SchemaValidation`, `SchemaVersionMismatch`, `UnsupportedSchemaVersion`
- `From` implementations for common error types
- Constructor methods for ergonomic error creation

## Extensibility

### Adding New Entity Types

1. Add variant to `EntityType` enum
2. Add validation logic in `validate_entity()`
3. Register schema in `SchemaRegistry`

### Adding New Relationship Types

1. Add variant to `RelationshipType` enum
2. Implement `reverse_type()` if bidirectional
3. Add validation if needed

### Adding New Observation Types

1. Add variant to `ObservationType` enum
2. Define observed value schema
3. Add to validation if type-specific

### Custom Types

All enums have `Custom` variant + optional `custom_type` string for extensions without upstream changes.

## Dependencies

| Crate | Purpose | Version Policy |
|-------|---------|----------------|
| `serde` | Serialization | Latest stable |
| `uuid` | UUID generation | v4, v7, serde |
| `chrono` | Timestamps | serde, clock |
| `time` | Alternative time | serde, formatting |
| `sha2` | SHA-256/512 | Latest stable |
| `url` | URL parsing | Latest stable |
| `thiserror` | Error derive | Latest stable |
| `validator` | Validation derive | Latest stable |
| `indexmap` | Ordered maps | Latest stable |
| `semver` | Version parsing | Latest stable |

No GUI, database, networking, or cloud dependencies.

## Integration with Maemstorm Ecosystem

| Project | Responsibility | Uses mcore |
|---------|----------------|------------|
| `mint` | Metadata analysis | Entity, Observation, Source |
| `dart` | Domain intelligence | Entity, Relationship, Source |
| `echo` | Entity correlation | Entity, Relationship, Observation |
| `tide` | Timeline analysis | Timestamp, TimestampRange |
| `sift` | Source verification | Source, Confidence, Collection |
| `vera` | Evidence management | EvidenceReference, IntegrityHash |
| `osir` | Investigation workspace | All types |
| `mstore` | Persistence | Serialization, Schema |
| `mconfig` | Configuration | Validation |
| `mlog` | Logging | Error, types |
| `mapi` | External APIs | Serialization, types |

## Future Considerations

1. **Schema evolution** — Migration tooling for major version changes
2. **Binary serialization** — Optional MessagePack/CBOR support
3. **Graph algorithms** — Re-export petgraph integration
4. **Streaming** — Serde streaming for large datasets
5. **WASM support** — Verify no incompatible dependencies