# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Initial release of Maemstorm Core (mcore)
- Strongly-typed identifiers (EntityId, RelationshipId, ObservationId, SourceId, EvidenceId, InvestigationId, CollectionId) with UUID v7
- Intelligence data model: Entity, Relationship, Observation, Attribute
- Provenance system: Source, Collection, Confidence
- Evidence integrity: EvidenceReference, IntegrityHash (SHA-256, SHA-512)
- Schema versioning with SemVer and compatibility checking
- Validation and normalization utilities
- Comprehensive test suite (unit, integration, property-based)
- Documentation: Architecture, Integration, Serialization, Error Handling

### Changed
- N/A

### Deprecated
- N/A

### Removed
- N/A

### Fixed
- N/A

### Security
- N/A

---

## [0.1.0] - 2026-12-07

### Added
- Core type system with identifiers, timestamps, and schema versioning
- Intelligence data model (Entity, Relationship, Observation, Attribute)
- Provenance tracking (Source, Collection, Confidence)
- Evidence integrity primitives (EvidenceReference, IntegrityHash)
- Serialization with schema registry
- Validation and normalization utilities
- Full test coverage
- Documentation

---

## Release Template

For future releases, use this template:

```markdown
## [X.Y.Z] - YYYY-MM-DD

### Added
- New features

### Changed
- Changes to existing functionality

### Deprecated
- Soon-to-be removed features

### Removed
- Removed features

### Fixed
- Bug fixes

### Security
- Security fixes
```