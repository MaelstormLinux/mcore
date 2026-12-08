//! Confidence assessment for Maemstorm provenance.
//!
//! Provides structured confidence levels for observations and assessments,
//! distinguishing source reliability from observation credibility.

use crate::error::{Error, Result};
use crate::types::timestamps::Timestamp;
use crate::types::version::{SchemaVersion, Versioned};
use serde::{Deserialize, Serialize};
use std::fmt;
use validator::Validate;

/// Confidence level classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum ConfidenceLevel {
    /// Very low confidence (0-20%).
    VeryLow,
    /// Low confidence (20-40%).
    Low,
    /// Moderate confidence (40-60%).
    Medium,
    /// High confidence (60-80%).
    High,
    /// Very high confidence (80-100%).
    VeryHigh,
}

impl ConfidenceLevel {
    /// Get the numeric score range for this level.
    pub fn score_range(&self) -> (f64, f64) {
        match self {
            ConfidenceLevel::VeryLow => (0.0, 0.2),
            ConfidenceLevel::Low => (0.2, 0.4),
            ConfidenceLevel::Medium => (0.4, 0.6),
            ConfidenceLevel::High => (0.6, 0.8),
            ConfidenceLevel::VeryHigh => (0.8, 1.0),
        }
    }

    /// Get the midpoint score for this level.
    pub fn midpoint_score(&self) -> f64 {
        let (min, max) = self.score_range();
        f64::midpoint(min, max)
    }

    /// Create a confidence level from a numeric score (0.0-1.0).
    pub fn from_score(score: f64) -> Self {
        if score < 0.0 || score > 1.0 {
            return ConfidenceLevel::Medium; // Default for invalid scores
        }
        if score < 0.2 {
            ConfidenceLevel::VeryLow
        } else if score < 0.4 {
            ConfidenceLevel::Low
        } else if score < 0.6 {
            ConfidenceLevel::Medium
        } else if score < 0.8 {
            ConfidenceLevel::High
        } else {
            ConfidenceLevel::VeryHigh
        }
    }
}

impl fmt::Display for ConfidenceLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            ConfidenceLevel::VeryLow => "very_low",
            ConfidenceLevel::Low => "low",
            ConfidenceLevel::Medium => "medium",
            ConfidenceLevel::High => "high",
            ConfidenceLevel::VeryHigh => "very_high",
        };
        write!(f, "{}", s)
    }
}

impl std::str::FromStr for ConfidenceLevel {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "very_low" => Ok(ConfidenceLevel::VeryLow),
            "low" => Ok(ConfidenceLevel::Low),
            "medium" => Ok(ConfidenceLevel::Medium),
            "high" => Ok(ConfidenceLevel::High),
            "very_high" => Ok(ConfidenceLevel::VeryHigh),
            _ => Err(Error::invalid_confidence(format!(
                "unknown confidence level: {}",
                s
            ))),
        }
    }
}

/// A confidence assessment for an observation or analytical judgment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Validate)]
#[serde(rename_all = "snake_case")]
pub struct Confidence {
    /// Confidence level.
    pub level: ConfidenceLevel,
    /// Numeric score (0.0 to 1.0).
    #[validate(range(min = 0.0, max = 1.0))]
    pub score: f64,
    /// Optional rationale/explanation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rationale: Option<String>,
    /// Assessor identifier (analyst, tool, etc.).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assessor: Option<String>,
    /// Assessment timestamp.
    pub assessed_at: Timestamp,
    /// Schema version.
    #[serde(default = "SchemaVersion::default")]
    pub schema_version: SchemaVersion,
}

impl Confidence {
    /// Get a builder for constructing a Confidence.
    pub fn builder() -> ConfidenceBuilder {
        ConfidenceBuilder::default()
    }

    /// Create a confidence from a level (uses midpoint score).
    pub fn from_level(level: ConfidenceLevel) -> Self {
        Self {
            level,
            score: level.midpoint_score(),
            rationale: None,
            assessor: None,
            assessed_at: Timestamp::now(),
            schema_version: SchemaVersion::CURRENT,
        }
    }

    /// Create a confidence from a numeric score.
    pub fn from_score(score: f64) -> Result<Self> {
        if !(0.0..=1.0).contains(&score) {
            return Err(Error::invalid_confidence(
                "score must be between 0.0 and 1.0",
            ));
        }
        Ok(Self {
            level: ConfidenceLevel::from_score(score),
            score,
            rationale: None,
            assessor: None,
            assessed_at: Timestamp::now(),
            schema_version: SchemaVersion::CURRENT,
        })
    }

    /// Get the confidence level.
    pub fn level(&self) -> ConfidenceLevel {
        self.level
    }

    /// Get the numeric score.
    pub fn score(&self) -> f64 {
        self.score
    }

    /// Get the rationale.
    pub fn rationale(&self) -> Option<&str> {
        self.rationale.as_deref()
    }

    /// Get the assessor.
    pub fn assessor(&self) -> Option<&str> {
        self.assessor.as_deref()
    }

    /// Get the assessment timestamp.
    pub fn assessed_at(&self) -> Timestamp {
        self.assessed_at
    }

    /// Get the schema version.
    pub fn schema_version(&self) -> SchemaVersion {
        self.schema_version
    }

    /// Check if this confidence is consistent (score matches level).
    pub fn is_consistent(&self) -> bool {
        let (min, max) = self.level.score_range();
        self.score >= min && self.score <= max
    }
}

impl Versioned for Confidence {
    fn schema_version(&self) -> SchemaVersion {
        self.schema_version
    }
}

impl fmt::Display for Confidence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({:.0}%)", self.level, self.score * 100.0)
    }
}

/// Builder for constructing Confidence instances.
#[derive(Debug, Default, Clone)]
pub struct ConfidenceBuilder {
    level: Option<ConfidenceLevel>,
    score: Option<f64>,
    rationale: Option<String>,
    assessor: Option<String>,
    assessed_at: Option<Timestamp>,
}

impl ConfidenceBuilder {
    /// Set the confidence level.
    pub fn level(mut self, level: ConfidenceLevel) -> Self {
        self.level = Some(level);
        self
    }

    /// Set the numeric score (0.0 to 1.0).
    pub fn score(mut self, score: f64) -> Self {
        self.score = Some(score);
        self
    }

    /// Set the rationale.
    pub fn rationale(mut self, rationale: impl Into<String>) -> Self {
        self.rationale = Some(rationale.into());
        self
    }

    /// Set the assessor.
    pub fn assessor(mut self, assessor: impl Into<String>) -> Self {
        self.assessor = Some(assessor.into());
        self
    }

    /// Set the assessment timestamp (defaults to now).
    pub fn assessed_at(mut self, assessed_at: Timestamp) -> Self {
        self.assessed_at = Some(assessed_at);
        self
    }

    /// Build the confidence.
    pub fn build(self) -> Result<Confidence> {
        let level = self.level;
        let score = self.score;
        let now = Timestamp::now();

        let (level, score) = match (level, score) {
            (Some(l), Some(s)) => {
                if !(0.0..=1.0).contains(&s) {
                    return Err(Error::invalid_confidence(
                        "score must be between 0.0 and 1.0",
                    ));
                }
                (l, s)
            }
            (Some(l), None) => (l, l.midpoint_score()),
            (None, Some(s)) => {
                if !(0.0..=1.0).contains(&s) {
                    return Err(Error::invalid_confidence(
                        "score must be between 0.0 and 1.0",
                    ));
                }
                (ConfidenceLevel::from_score(s), s)
            }
            (None, None) => {
                return Err(Error::invalid_confidence(
                    "either level or score is required",
                ));
            }
        };

        let confidence = Confidence {
            level,
            score,
            rationale: self.rationale,
            assessor: self.assessor,
            assessed_at: self.assessed_at.unwrap_or(now),
            schema_version: SchemaVersion::CURRENT,
        };

        confidence
            .validate()
            .map_err(|e| Error::validation(e.to_string()))?;
        Ok(confidence)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_confidence_level_score_range() {
        assert_eq!(ConfidenceLevel::VeryLow.score_range(), (0.0, 0.2));
        assert_eq!(ConfidenceLevel::Low.score_range(), (0.2, 0.4));
        assert_eq!(ConfidenceLevel::Medium.score_range(), (0.4, 0.6));
        assert_eq!(ConfidenceLevel::High.score_range(), (0.6, 0.8));
        assert_eq!(ConfidenceLevel::VeryHigh.score_range(), (0.8, 1.0));
    }

    #[test]
    fn test_confidence_level_midpoint() {
        for (level, expected) in [
            (ConfidenceLevel::VeryLow, 0.1),
            (ConfidenceLevel::Low, 0.3),
            (ConfidenceLevel::Medium, 0.5),
            (ConfidenceLevel::High, 0.7),
            (ConfidenceLevel::VeryHigh, 0.9),
        ] {
            assert!(
                (level.midpoint_score() - expected).abs() < 1e-9,
                "midpoint for {:?} was {}",
                level,
                level.midpoint_score()
            );
        }
    }

    #[test]
    fn test_confidence_level_from_score() {
        assert_eq!(ConfidenceLevel::from_score(0.1), ConfidenceLevel::VeryLow);
        assert_eq!(ConfidenceLevel::from_score(0.3), ConfidenceLevel::Low);
        assert_eq!(ConfidenceLevel::from_score(0.5), ConfidenceLevel::Medium);
        assert_eq!(ConfidenceLevel::from_score(0.7), ConfidenceLevel::High);
        assert_eq!(ConfidenceLevel::from_score(0.9), ConfidenceLevel::VeryHigh);
        assert_eq!(ConfidenceLevel::from_score(-0.1), ConfidenceLevel::Medium); // Invalid defaults to Medium
        assert_eq!(ConfidenceLevel::from_score(1.1), ConfidenceLevel::Medium); // Invalid defaults to Medium
    }

    #[test]
    fn test_confidence_from_level() {
        let conf = Confidence::from_level(ConfidenceLevel::High);
        assert_eq!(conf.level(), ConfidenceLevel::High);
        assert_eq!(conf.score(), 0.7);
    }

    #[test]
    fn test_confidence_from_score() {
        let conf = Confidence::from_score(0.85).unwrap();
        assert_eq!(conf.level(), ConfidenceLevel::VeryHigh);
        assert_eq!(conf.score(), 0.85);
    }

    #[test]
    fn test_confidence_from_score_invalid() {
        let result = Confidence::from_score(-0.1);
        assert!(result.is_err());

        let result = Confidence::from_score(1.1);
        assert!(result.is_err());
    }

    #[test]
    fn test_confidence_builder_level() {
        let conf = Confidence::builder()
            .level(ConfidenceLevel::High)
            .rationale("Multiple independent sources confirm")
            .assessor("analyst_john")
            .build()
            .unwrap();

        assert_eq!(conf.level(), ConfidenceLevel::High);
        assert_eq!(conf.score(), 0.7);
        assert_eq!(
            conf.rationale(),
            Some("Multiple independent sources confirm")
        );
        assert_eq!(conf.assessor(), Some("analyst_john"));
    }

    #[test]
    fn test_confidence_builder_score() {
        let conf = Confidence::builder().score(0.9).build().unwrap();

        assert_eq!(conf.level(), ConfidenceLevel::VeryHigh);
        assert_eq!(conf.score(), 0.9);
    }

    #[test]
    fn test_confidence_builder_both() {
        let conf = Confidence::builder()
            .level(ConfidenceLevel::High)
            .score(0.75)
            .build()
            .unwrap();

        assert_eq!(conf.level(), ConfidenceLevel::High);
        assert_eq!(conf.score(), 0.75);
    }

    #[test]
    fn test_confidence_builder_missing() {
        let result = Confidence::builder().build();
        assert!(result.is_err());
    }

    #[test]
    fn test_confidence_is_consistent() {
        let conf = Confidence::from_level(ConfidenceLevel::High);
        assert!(conf.is_consistent());

        let conf = Confidence::builder()
            .level(ConfidenceLevel::High)
            .score(0.9) // High level but VeryHigh score
            .build()
            .unwrap();
        assert!(!conf.is_consistent());
    }

    #[test]
    fn test_confidence_serialization() {
        let conf = Confidence::from_level(ConfidenceLevel::High);
        let json = serde_json::to_string(&conf).unwrap();
        let deserialized: Confidence = serde_json::from_str(&json).unwrap();
        assert_eq!(conf, deserialized);
    }

    #[test]
    fn test_confidence_level_display() {
        assert_eq!(ConfidenceLevel::VeryLow.to_string(), "very_low");
        assert_eq!(ConfidenceLevel::Medium.to_string(), "medium");
        assert_eq!(ConfidenceLevel::VeryHigh.to_string(), "very_high");
    }

    #[test]
    fn test_confidence_level_from_str() {
        assert_eq!(
            ConfidenceLevel::from_str("very_low").unwrap(),
            ConfidenceLevel::VeryLow
        );
        assert_eq!(
            ConfidenceLevel::from_str("high").unwrap(),
            ConfidenceLevel::High
        );
        assert!(ConfidenceLevel::from_str("unknown").is_err());
    }

    #[test]
    fn test_confidence_display() {
        let conf = Confidence::from_level(ConfidenceLevel::High);
        let s = conf.to_string();
        assert!(s.contains("high"));
        assert!(s.contains("70%"));
    }
}
