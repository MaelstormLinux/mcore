<!-- cargo-rdme start -->

Maelstorm Core (mcore) - Foundational shared library for the Maelstorm intelligence ecosystem.

This crate provides the common data structures, identifiers, provenance tracking,
evidence integrity primitives, serialization, and validation utilities used by
all Maemstorm utilities.

# Modules

- [`error`](https://docs.rs/mcore/latest/mcore/error/) - Error types and result aliases
- [`types`](https://docs.rs/mcore/latest/mcore/types/) - Core type definitions including identifiers, timestamps, and versioning
- [`intelligence`](https://docs.rs/mcore/latest/mcore/intelligence/) - Intelligence data model (entities, relationships, observations, attributes)
- [`provenance`](https://docs.rs/mcore/latest/mcore/provenance/) - Provenance tracking (sources, collections, confidence assessments)
- [`evidence`](https://docs.rs/mcore/latest/mcore/evidence/) - Evidence integrity (references, hashing, verification)
- [`serialization`](https://docs.rs/mcore/latest/mcore/serialization/) - Serialization schemas and version management
- [`utilities`](https://docs.rs/mcore/latest/mcore/utilities/) - Validation and normalization utilities

# Example

```rust
use mcore::{Entity, EntityType, Source};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source = Source::new("https://example.org")?;

    let entity = Entity::builder()
        .entity_type(EntityType::Domain)
        .name("example.org")
        .source(*source.id())
        .build()?;

    println!("Created entity: {:#?}", entity);
    Ok(())
}
```

<!-- cargo-rdme end -->

---
Made with <3 by the Maelstorm Community
