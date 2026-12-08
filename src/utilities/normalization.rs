//! Normalization utilities for Maemstorm.
//!
//! Provides string and URL normalization that preserves original values.

use crate::error::{Error, Result};
use serde::{Deserialize, Serialize};
use std::fmt;
use url::Url;

/// A normalized value with both original and normalized forms.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NormalizedValue {
    /// Original value before normalization.
    pub original: String,
    /// Normalized value.
    pub normalized: String,
    /// Normalization method applied.
    pub method: String,
}

impl NormalizedValue {
    /// Create a new normalized value.
    pub fn new(
        original: impl Into<String>,
        normalized: impl Into<String>,
        method: impl Into<String>,
    ) -> Self {
        Self {
            original: original.into(),
            normalized: normalized.into(),
            method: method.into(),
        }
    }

    /// Get the original value.
    pub fn original(&self) -> &str {
        &self.original
    }

    /// Get the normalized value.
    pub fn normalized(&self) -> &str {
        &self.normalized
    }

    /// Get the normalization method.
    pub fn method(&self) -> &str {
        &self.method
    }

    /// Check if normalization changed the value.
    pub fn changed(&self) -> bool {
        self.original != self.normalized
    }
}

impl fmt::Display for NormalizedValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} -> {} [{}]",
            self.original, self.normalized, self.method
        )
    }
}

/// Normalization methods.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Normalization {
    /// Lowercase the string.
    Lowercase,
    /// Trim whitespace.
    Trim,
    /// Lowercase and trim.
    LowercaseTrim,
    /// Normalize URL (lowercase host, remove default ports, etc.).
    Url,
    /// Normalize domain (lowercase, remove trailing dot).
    Domain,
    /// Normalize email (lowercase domain part).
    Email,
    /// Normalize IP (expand IPv6, remove leading zeros).
    Ip,
    /// Remove extra whitespace.
    CollapseWhitespace,
    /// Custom normalization.
    Custom,
}

impl Normalization {
    /// Apply normalization to a string.
    pub fn apply(self, input: &str) -> NormalizedValue {
        let normalized = match self {
            Normalization::Lowercase => input.to_lowercase(),
            Normalization::Trim => input.trim().to_string(),
            Normalization::LowercaseTrim => input.trim().to_lowercase(),
            Normalization::Url => normalize_url_string(input),
            Normalization::Domain => normalize_domain_string(input),
            Normalization::Email => normalize_email_string(input),
            Normalization::Ip => normalize_ip_string(input),
            Normalization::CollapseWhitespace => collapse_whitespace(input),
            Normalization::Custom => input.to_string(), // No-op for custom
        };

        NormalizedValue::new(input.to_string(), normalized, self.to_string())
    }

    /// Get the method name.
    pub fn method_name(&self) -> &'static str {
        match self {
            Normalization::Lowercase => "lowercase",
            Normalization::Trim => "trim",
            Normalization::LowercaseTrim => "lowercase_trim",
            Normalization::Url => "url",
            Normalization::Domain => "domain",
            Normalization::Email => "email",
            Normalization::Ip => "ip",
            Normalization::CollapseWhitespace => "collapse_whitespace",
            Normalization::Custom => "custom",
        }
    }
}

impl fmt::Display for Normalization {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.method_name())
    }
}

/// Normalize a string with default method (lowercase and trim).
pub fn normalize_string(input: &str) -> NormalizedValue {
    Normalization::LowercaseTrim.apply(input)
}

/// Normalize a URL string.
pub fn normalize_url(input: &str) -> Result<NormalizedValue> {
    if input.trim().is_empty() {
        return Err(Error::invalid_url("empty URL"));
    }
    Ok(Normalization::Url.apply(input))
}

/// Normalize a URL string (internal, no error).
fn normalize_url_string(input: &str) -> String {
    match Url::parse(input.trim()) {
        Ok(mut url) => {
            // Lowercase host
            if let Some(host) = url.host_str() {
                let _ = url.set_host(Some(&host.to_lowercase()));
            }
            // Remove default ports
            if url.port() == Some(80) && url.scheme() == "http" {
                let _ = url.set_port(None);
            } else if url.port() == Some(443) && url.scheme() == "https" {
                let _ = url.set_port(None);
            }
            // Remove fragment
            url.set_fragment(None);
            url.to_string()
        }
        Err(_) => input.trim().to_lowercase(),
    }
}

/// Normalize a domain string.
pub fn normalize_domain(input: &str) -> NormalizedValue {
    Normalization::Domain.apply(input)
}

fn normalize_domain_string(input: &str) -> String {
    let trimmed = input.trim();
    let lower = trimmed.to_lowercase();
    // Remove trailing dot if present (FQDN)
    lower.trim_end_matches('.').to_string()
}

/// Normalize an email string.
pub fn normalize_email(input: &str) -> NormalizedValue {
    Normalization::Email.apply(input)
}

fn normalize_email_string(input: &str) -> String {
    let trimmed = input.trim();
    let parts: Vec<&str> = trimmed.split('@').collect();
    if parts.len() == 2 {
        format!("{}@{}", parts[0], parts[1].to_lowercase())
    } else {
        trimmed.to_lowercase()
    }
}

/// Normalize an IP string.
pub fn normalize_ip(input: &str) -> Result<NormalizedValue> {
    if input.trim().is_empty() {
        return Err(Error::invalid_evidence("empty IP"));
    }
    Ok(Normalization::Ip.apply(input))
}

fn normalize_ip_string(input: &str) -> String {
    let trimmed = input.trim();
    // Try to parse and reformat
    if let Ok(ip) = trimmed.parse::<std::net::IpAddr>() {
        ip.to_string()
    } else {
        trimmed.to_string()
    }
}

/// Collapse multiple whitespace characters into single spaces.
fn collapse_whitespace(input: &str) -> String {
    input.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Normalize a string with multiple methods applied in sequence.
pub fn normalize_chain(input: &str, methods: &[Normalization]) -> Vec<NormalizedValue> {
    let mut current = input.to_string();
    let mut results = Vec::new();

    for method in methods {
        let result = method.apply(&current);
        current = result.normalized().to_string();
        results.push(result);
    }

    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_string() {
        let result = normalize_string("  Hello World  ");
        assert_eq!(result.original(), "  Hello World  ");
        assert_eq!(result.normalized(), "hello world");
        assert!(result.changed());
    }

    #[test]
    fn test_normalize_lowercase() {
        let result = Normalization::Lowercase.apply("HELLO");
        assert_eq!(result.normalized(), "hello");
    }

    #[test]
    fn test_normalize_trim() {
        let result = Normalization::Trim.apply("  hello  ");
        assert_eq!(result.normalized(), "hello");
    }

    #[test]
    fn test_normalize_url() {
        let result = normalize_url("HTTPS://EXAMPLE.ORG:443/PATH#fragment").unwrap();
        assert_eq!(result.normalized(), "https://example.org/PATH");

        let result = normalize_url("http://example.org:80/path").unwrap();
        assert_eq!(result.normalized(), "http://example.org/path");

        let result = normalize_url("https://example.org:8080/path").unwrap();
        assert_eq!(result.normalized(), "https://example.org:8080/path");
    }

    #[test]
    fn test_normalize_domain() {
        let result = normalize_domain("  EXAMPLE.ORG.  ");
        assert_eq!(result.normalized(), "example.org");

        let result = normalize_domain("Sub.Example.Org");
        assert_eq!(result.normalized(), "sub.example.org");
    }

    #[test]
    fn test_normalize_email() {
        let result = normalize_email("  User@EXAMPLE.ORG  ");
        assert_eq!(result.normalized(), "User@example.org");

        let result = normalize_email("user@EXAMPLE.ORG");
        assert_eq!(result.normalized(), "user@example.org");
    }

    #[test]
    fn test_normalize_ip() {
        let result = normalize_ip("  192.0.2.1  ").unwrap();
        assert_eq!(result.normalized(), "192.0.2.1");

        let result = normalize_ip("2001:db8::1").unwrap();
        assert_eq!(result.normalized(), "2001:db8::1");
    }

    #[test]
    fn test_collapse_whitespace() {
        let result = Normalization::CollapseWhitespace.apply("hello    world\t\nfoo");
        assert_eq!(result.normalized(), "hello world foo");
    }

    #[test]
    fn test_normalize_chain() {
        let input = "  HTTPS://EXAMPLE.ORG:443/PATH  ";
        let results = normalize_chain(input, &[Normalization::Trim, Normalization::Url]);

        assert_eq!(results.len(), 2);
        assert_eq!(results[0].normalized(), "HTTPS://EXAMPLE.ORG:443/PATH");
        assert_eq!(results[1].normalized(), "https://example.org/PATH");
    }

    #[test]
    fn test_normalized_value_display() {
        let nv = NormalizedValue::new("original", "normalized", "test");
        let s = nv.to_string();
        assert!(s.contains("original"));
        assert!(s.contains("normalized"));
        assert!(s.contains("test"));
    }

    #[test]
    fn test_normalization_method_names() {
        assert_eq!(Normalization::Lowercase.method_name(), "lowercase");
        assert_eq!(Normalization::Url.method_name(), "url");
        assert_eq!(Normalization::Custom.method_name(), "custom");
    }
}
