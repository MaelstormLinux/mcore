# mcore Serialization Format

This document describes the JSON serialization format used by `mcore` for all data structures.

## General Conventions

- **Encoding**: UTF-8
- **Format**: JSON (RFC 8259)
- **Identifiers**: Prefixed UUID strings (e.g., `"ent_018f2e3a-7b4c-7c8a-8d9e-0f1a2b3c4d5e"`)
- **Timestamps**: RFC3339 format (e.g., `"2024-01-15T10:30:00.123456789Z"`)
- **Versions**: Semantic versioning strings (e.g., `"0.1.0"`)
- **Enums**: Snake_case strings (e.g., `"domain"`, `"resolves_to"`)
- **Optional fields**: Omitted when `None` (not `null`)
- **Empty collections**: Omitted when empty (not `[]`)

## Identifier Format

All identifiers use prefixed UUID v7:

| Type | Prefix | Example |
|------|--------|---------|
| Entity | `ent_` | `ent_018f2e3a-7b4c-7c8a-8d9e-0f1a2b3c4d5e` |
| Relationship | `rel_` | `rel_018f2e3a-7b4c-7c8a-8d9e-0f1a2b3c4d5e` |
| Observation | `obs_` | `obs_018f2e3a-7b4c-7c8a-8d9e-0f1a2b3c4d5e` |
| Source | `src_` | `src_018f2e3a-7b4c-7c8a-8d9e-0f1a2b3c4d5e` |
| Evidence | `evd_` | `evd_018f2e3a-7b4c-7c8a-8d9e-0f1a2b3c4d5e` |
| Investigation | `inv_` | `inv_018f2e3a-7b4c-7c8a-8d9e-0f1a2b3c4d5e` |
| Collection | `col_` | `col_018f2e3a-7b4c-7c8a-8d9e-0f1a2b3c4d5e` |

## Entity

```json
{
  "id": "ent_018f2e3a-7b4c-7c8a-8d9e-0f1a2b3c4d5e",
  "entity_type": "domain",
  "name": "example.org",
  "description": "Target domain for analysis",
  "attributes": {
    "registrar": {
      "key": "registrar",
      "value": {"type": "string", "value": "Example Registrar Inc."},
      "description": "Domain registrar",
      "source_ids": ["src_018f2e3a-7b4c-7c8a-8d9e-0f1a2b3c4d5e"],
      "derived": false
    },
    "created_date": {
      "key": "created_date",
      "value": {"type": "string", "value": "2020-01-15"},
      "source_ids": [],
      "derived": false
    }
  },
  "source_ids": ["src_018f2e3a-7b4c-7c8a-8d9e-0f1a2b3c4d5e"],
  "created_at": "2024-01-15T10:30:00Z",
  "updated_at": "2024-01-15T10:30:00Z",
  "schema_version": "0.1.0",
  "custom_type": null
}
```

### Entity Types

| Value | Description |
|-------|-------------|
| `domain` | Internet domain name |
| `ip_address` | IP address (v4 or v6) |
| `asn` | Autonomous System Number |
| `email` | Email address |
| `person` | Person name |
| `organization` | Organization or company |
| `location` | Physical location |
| `document` | Document or file |
| `crypto_address` | Cryptocurrency address |
| `social_handle` | Social media handle |
| `phone_number` | Phone number |
| `url` | URL |
| `hash` | Hash (file, certificate, etc.) |
| `certificate` | Certificate (SSL/TLS, etc.) |
| `vulnerability` | Vulnerability (CVE, etc.) |
| `malware` | Malware family or sample |
| `threat_actor` | Threat actor or group |
| `campaign` | Campaign or operation |
| `infrastructure` | Infrastructure (server, hosting, etc.) |
| `custom` | Custom type (requires `custom_type` field) |

## Relationship

```json
{
  "id": "rel_018f2e3a-7b4c-7c8a-8d9e-0f1a2b3c4d5e",
  "relationship_type": "resolves_to",
  "source_entity_id": "ent_018f2e3a-7b4c-7c8a-8d9e-0f1a2b3c4d5e",
  "target_entity_id": "ent_018f2e3b-7b4c-7c8a-8d9e-0f1a2b3c4d5f",
  "description": "DNS A record resolution",
  "attributes": {
    "record_type": {
      "key": "record_type",
      "value": {"type": "string", "value": "A"},
      "source_ids": ["src_018f2e3a-7b4c-7c8a-8d9e-0f1a2b3c4d5e"],
      "derived": false
    },
    "ttl": {
      "key": "ttl",
      "value": {"type": "integer", "value": 300},
      "source_ids": [],
      "derived": false
    }
  },
  "observation_ids": ["obs_018f2e3a-7b4c-7c8a-8d9e-0f1a2b3c4d5e"],
  "source_ids": ["src_018f2e3a-7b4c-7c8a-8d9e-0f1a2b3c4d5e"],
  "created_at": "2024-01-15T10:30:00Z",
  "updated_at": "2024-01-15T10:30:00Z",
  "schema_version": "0.1.0",
  "custom_type": null
}
```

### Relationship Types

| Value | Description | Bidirectional |
|-------|-------------|---------------|
| `resolves_to` | Domain resolves to IP | Yes |
| `subdomain_of` | Subdomain relationship | No |
| `belongs_to_asn` | IP belongs to ASN | No |
| `sent_from_domain` | Email from domain | No |
| `sent_from_ip` | Email from IP | No |
| `works_for` | Person works for org | No |
| `member_of` | Person member of org | No |
| `located_at` | Org located at location | No |
| `hosts` | Infrastructure hosts domain | No |
| `runs_service` | Infrastructure runs service | No |
| `issued_for` | Certificate issued for | Yes (with `issued_by`) |
| `issued_by` | Certificate issued by CA | Yes (with `issued_for`) |
| `affects` | Vulnerability affects software | No |
| `communicates_with` | Malware communicates with infra | Yes |
| `uses_infrastructure` | Threat actor uses infra | No |
| `conducts_campaign` | Threat actor conducts campaign | No |
| `targets` | Campaign targets entity | No |
| `related_to` | Generic relationship | Yes |
| `custom` | Custom type (requires `custom_type`) | No |

## Observation

```json
{
  "id": "obs_018f2e3a-7b4c-7c8a-8d9e-0f1a2b3c4d5e",
  "observation_type": "dns_resolution",
  "subject_entity_id": "ent_018f2e3a-7b4c-7c8a-8d9e-0f1a2b3c4d5e",
  "observed_value": {
    "record_type": "A",
    "value": "192.0.2.1",
    "ttl": 300,
    "resolver": "8.8.8.8"
  },
  "description": "DNS A record query response",
  "attributes": {
    "query_type": {
      "key": "query_type",
      "value": {"type": "string", "value": "A"},
      "source_ids": [],
      "derived": false
    }
  },
  "source_id": "src_018f2e3a-7b4c-7c8a-8d9e-0f1a2b3c4d5e",
  "collected_at": "2024-01-15T10:30:00Z",
  "confidence": {
    "level": "high",
    "score": 0.95,
    "rationale": "Authoritative DNS response",
    "assessor": "dns_collector",
    "assessed_at": "2024-01-15T10:30:00Z",
    "schema_version": "0.1.0"
  },
  "schema_version": "0.1.0",
  "custom_type": null
}
```

### Observation Types

| Value | Description |
|-------|-------------|
| `dns_resolution` | DNS resolution observed |
| `whois_record` | WHOIS record observed |
| `certificate` | SSL/TLS certificate observed |
| `http_response` | HTTP response observed |
| `network_scan` | Network scan result |
| `file_hash` | File hash observed |
| `email_header` | Email header observed |
| `social_media_post` | Social media post |
| `document_content` | Document content |
| `vulnerability_scan` | Vulnerability scan result |
| `malware_analysis` | Malware analysis result |
| `threat_intel_report` | Threat intelligence report |
| `human_assessment` | Human analysis |
| `custom` | Custom type (requires `custom_type`) |

## Attribute Value

Attribute values use tagged JSON format:

```json
// String
{"type": "string", "value": "example.org"}

// Integer
{"type": "integer", "value": 42}

// Float
{"type": "float", "value": 3.14}

// Boolean
{"type": "boolean", "value": true}

// Array
{"type": "array", "value": [
  {"type": "string", "value": "item1"},
  {"type": "integer", "value": 2}
]}

// Object
{"type": "object", "value": {
  "key1": {"type": "string", "value": "value1"},
  "key2": {"type": "integer", "value": 42}
}}

// Timestamp
{"type": "timestamp", "value": "2024-01-15T10:30:00Z"}

// Null
{"type": "null", "value": null}
```

## Source

```json
{
  "id": "src_018f2e3a-7b4c-7c8a-8d9e-0f1a2b3c4d5e",
  "source_type": "web",
  "name": "DNSDB API",
  "description": "Passive DNS database",
  "url": "https://api.dnsdb.info",
  "reliability": "high",
  "attributes": {
    "api_version": {
      "key": "api_version",
      "value": {"type": "string", "value": "v2"},
      "source_ids": [],
      "derived": false
    }
  },
  "created_at": "2024-01-15T10:30:00Z",
  "updated_at": "2024-01-15T10:30:00Z",
  "schema_version": "0.1.0",
  "custom_type": null
}
```

### Source Types

| Value | Description |
|-------|-------------|
| `web` | Web page or online resource |
| `document` | Document file |
| `human` | Human analyst |
| `tool` | Automated tool/scanner |
| `api` | API service/feed |
| `database` | Database/dataset |
| `email` | Email message |
| `social_media` | Social media post |
| `network_capture` | Network capture (PCAP) |
| `file_system` | File system artifact |
| `memory_dump` | Memory dump/forensic image |
| `custom` | Custom type |

### Source Reliability

| Value | Description |
|-------|-------------|
| `high` | Highly reliable (official sources) |
| `medium` | Generally reliable |
| `unknown` | Unknown/mixed reliability |
| `low` | Known unreliable/biased |

## Collection

```json
{
  "id": "col_018f2e3a-7b4c-7c8a-8d9e-0f1a2b3c4d5e",
  "method": "api_query",
  "source_id": "src_018f2e3a-7b4c-7c8a-8d9e-0f1a2b3c4d5e",
  "collector": "dns_collector",
  "collector_version": "1.2.0",
  "collected_at": "2024-01-15T10:30:00Z",
  "duration_ms": 245,
  "parameters": {
    "query_type": {"type": "string", "value": "A"},
    "recursive": {"type": "boolean", "value": false}
  },
  "success": true,
  "error": null,
  "attributes": {},
  "schema_version": "0.1.0",
  "custom_type": null
}
```

### Collection Methods

| Value | Description |
|-------|-------------|
| `manual` | Manual human collection |
| `api_query` | Automated API query |
| `web_scraping` | Web scraping/crawling |
| `dns_query` | DNS query |
| `whois_query` | WHOIS query |
| `network_scan` | Network scan |
| `passive_dns` | Passive DNS monitoring |
| `certificate_transparency` | Certificate transparency logs |
| `file_hash` | File hash computation |
| `email_parsing` | Email parsing |
| `social_media_api` | Social media API |
| `threat_intel_feed` | Threat intelligence feed |
| `document_parsing` | Document parsing/OCR |
| `memory_forensics` | Memory forensics |
| `disk_forensics` | Disk forensics |
| `network_capture` | Network traffic capture |
| `custom` | Custom method |

## Confidence

```json
{
  "level": "high",
  "score": 0.95,
  "rationale": "Authoritative DNS response from multiple resolvers",
  "assessor": "dns_collector",
  "assessed_at": "2024-01-15T10:30:00Z",
  "schema_version": "0.1.0"
}
```

### Confidence Levels

| Level | Score Range | Midpoint |
|-------|-------------|----------|
| `very_low` | 0.0 - 0.2 | 0.1 |
| `low` | 0.2 - 0.4 | 0.3 |
| `medium` | 0.4 - 0.6 | 0.5 |
| `high` | 0.6 - 0.8 | 0.7 |
| `very_high` | 0.8 - 1.0 | 0.9 |

## Evidence Reference

```json
{
  "id": "evd_018f2e3a-7b4c-7c8a-8d9e-0f1a2b3c4d5e",
  "evidence_type": "file",
  "original_filename": "suspicious.pdf",
  "media_type": "application/pdf",
  "size_bytes": 1024576,
  "integrity_hash": {
    "algorithm": "sha256",
    "value": "a1b2c3d4e5f6..."  // 64 hex chars
  },
  "collected_at": "2024-01-15T10:30:00Z",
  "source_id": "src_018f2e3a-7b4c-7c8a-8d9e-0f1a2b3c4d5e",
  "description": "Suspected malicious document",
  "storage_path": "/evidence/2024/01/15/suspicious.pdf",
  "attributes": {
    "collection_method": {
      "key": "collection_method",
      "value": {"type": "string", "value": "disk_acquisition"},
      "source_ids": [],
      "derived": false
    }
  },
  "schema_version": "0.1.0",
  "custom_type": null
}
```

### Evidence Types

| Value | Description |
|-------|-------------|
| `disk_image` | Disk image/FS capture |
| `memory_dump` | Memory dump |
| `network_capture` | Network capture (PCAP) |
| `file` | File/document |
| `log` | Log file |
| `configuration` | Configuration file |
| `malware_sample` | Malware sample |
| `image` | Screenshot/image |
| `audio` | Audio recording |
| `video` | Video recording |
| `database_export` | Database export |
| `custom` | Custom type |

## Integrity Hash

```json
{
  "algorithm": "sha256",
  "value": "a1b2c3d4e5f6789012345678901234567890abcdef1234567890abcdef123456"
}
```

### Algorithms

| Algorithm | Bytes | Hex Length |
|-----------|-------|------------|
| `sha256` | 32 | 64 |
| `sha512` | 64 | 128 |

## Timestamp

RFC3339 format with nanosecond precision:

```json
"2024-01-15T10:30:00.123456789Z"
```

## Timestamp Range

```json
{
  "start": "2024-01-15T10:00:00Z",
  "end": "2024-01-15T11:00:00Z"
}
```

## Schema Version

Semantic versioning string:

```json
"0.1.0"
```

## Schema Compatibility

```json
{
  "data_version": "1.0.0",
  "expected_version": "1.2.0",
  "compatible": true,
  "migration_required": false,
  "breaking_changes": [],
  "migration_steps": []
}
```

## Error Responses

```json
{
  "error": "InvalidEntity",
  "message": "entity name cannot be empty",
  "details": {}
}
```

## Version History

| Schema Version | Date | Changes |
|----------------|------|---------|
| `0.1.0` | 2024-01-15 | Initial release |

## Migration Guidelines

### Minor Version (0.1.0 → 0.2.0)
- Add optional fields only
- No required field changes
- Backward compatible

### Major Version (0.1.0 → 1.0.0)
- May add/remove required fields
- May change field types
- Migration required
- Use `SchemaCompatibility` to detect

## Validation Rules

When deserializing:
1. All required fields present
2. Identifier prefixes match expected types
3. Timestamps parse as RFC3339
4. URLs parse as valid URLs
5. Hash lengths match algorithm
6. Enum values are known variants
7. Numeric ranges respected (confidence 0.0-1.0)
8. Schema version is supported

## Example Complete Document

```json
{
  "entities": [
    { ...entity... },
    { ...entity... }
  ],
  "relationships": [
    { ...relationship... }
  ],
  "observations": [
    { ...observation... }
  ],
  "sources": [
    { ...source... }
  ],
  "evidence": [
    { ...evidence... }
  ],
  "collections": [
    { ...collection... }
  ],
  "schema_version": "0.1.0"
}
```

This format enables tools to exchange complete intelligence graphs with full provenance.