//! Timestamp types for Maemstorm.
//!
//! Provides consistent timestamp handling with serialization support and
//! range operations for temporal queries.

use crate::error::{Error, Result};
use chrono::{DateTime, TimeZone, Utc};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::ops::{Add, Sub};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

/// High-precision timestamp with nanosecond resolution.
///
/// Uses `chrono::DateTime<Utc>` internally for timezone-aware UTC timestamps
/// with nanosecond precision. Serializes to RFC3339 format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Timestamp(DateTime<Utc>);

impl Timestamp {
    /// Create a new timestamp representing the current time.
    pub fn now() -> Self {
        Self(Utc::now())
    }

    /// Create a timestamp from a Unix timestamp (seconds since epoch).
    pub fn from_unix(secs: i64) -> Self {
        Self(
            Utc.timestamp_opt(secs, 0)
                .single()
                .expect("valid timestamp"),
        )
    }

    /// Create a timestamp from a Unix timestamp with nanoseconds.
    pub fn from_unix_nanos(secs: i64, nanos: u32) -> Self {
        Self(
            Utc.timestamp_opt(secs, nanos)
                .single()
                .expect("valid timestamp"),
        )
    }

    /// Create a timestamp from a `chrono::DateTime<Utc>`.
    pub fn from_chrono(dt: DateTime<Utc>) -> Self {
        Self(dt)
    }

    /// Create a timestamp from a `time::OffsetDateTime`.
    pub fn from_time(dt: OffsetDateTime) -> Self {
        let unix_time = dt.unix_timestamp();
        let nanos = dt.nanosecond();
        Self::from_unix_nanos(unix_time, nanos)
    }

    /// Create a timestamp from a `std::time::SystemTime`.
    pub fn from_system_time(st: SystemTime) -> Self {
        let duration = st.duration_since(UNIX_EPOCH).expect("time before epoch");
        Self::from_unix_nanos(duration.as_secs() as i64, duration.subsec_nanos())
    }

    /// Get the underlying `chrono::DateTime<Utc>`.
    pub fn as_chrono(&self) -> DateTime<Utc> {
        self.0
    }

    /// Get the underlying `time::OffsetDateTime`.
    pub fn as_time(&self) -> OffsetDateTime {
        OffsetDateTime::from_unix_timestamp(self.0.timestamp())
            .expect("valid timestamp")
            .replace_nanosecond(self.0.timestamp_subsec_nanos())
            .expect("valid nanosecond")
    }

    /// Get the Unix timestamp (seconds since epoch).
    pub fn as_unix(&self) -> i64 {
        self.0.timestamp()
    }

    /// Get the nanosecond component.
    pub fn as_nanos(&self) -> u32 {
        self.0.timestamp_subsec_nanos()
    }

    /// Format as RFC3339 string.
    pub fn to_rfc3339(&self) -> String {
        self.0.to_rfc3339()
    }

    /// Parse from RFC3339 string.
    pub fn from_rfc3339(s: &str) -> Result<Self> {
        Ok(Self(DateTime::parse_from_rfc3339(s)?.with_timezone(&Utc)))
    }

    /// Add a duration to this timestamp.
    pub fn checked_add(&self, duration: Duration) -> Self {
        Self(self.0 + chrono::Duration::from_std(duration).expect("duration fits"))
    }

    /// Subtract a duration from this timestamp.
    pub fn checked_sub(&self, duration: Duration) -> Self {
        Self(self.0 - chrono::Duration::from_std(duration).expect("duration fits"))
    }

    /// Get the duration since another timestamp.
    pub fn duration_since(&self, other: &Timestamp) -> Duration {
        (self.0 - other.0).to_std().expect("positive duration")
    }

    /// Check if this timestamp is within a range.
    pub fn is_within(&self, range: &TimestampRange) -> bool {
        range.contains(self)
    }
}

impl Default for Timestamp {
    fn default() -> Self {
        Self::now()
    }
}

impl fmt::Display for Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_rfc3339())
    }
}

impl Serialize for Timestamp {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.to_rfc3339())
    }
}

impl<'de> Deserialize<'de> for Timestamp {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        Self::from_rfc3339(&s).map_err(serde::de::Error::custom)
    }
}

impl Add<Duration> for Timestamp {
    type Output = Self;

    fn add(self, rhs: Duration) -> Self::Output {
        self.checked_add(rhs)
    }
}

impl Sub<Duration> for Timestamp {
    type Output = Self;

    fn sub(self, rhs: Duration) -> Self::Output {
        self.checked_sub(rhs)
    }
}

impl Sub<Timestamp> for Timestamp {
    type Output = Duration;

    fn sub(self, rhs: Timestamp) -> Self::Output {
        self.duration_since(&rhs)
    }
}

impl From<DateTime<Utc>> for Timestamp {
    fn from(dt: DateTime<Utc>) -> Self {
        Self::from_chrono(dt)
    }
}

impl From<OffsetDateTime> for Timestamp {
    fn from(dt: OffsetDateTime) -> Self {
        Self::from_time(dt)
    }
}

impl From<SystemTime> for Timestamp {
    fn from(st: SystemTime) -> Self {
        Self::from_system_time(st)
    }
}

/// A range of timestamps with inclusive bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct TimestampRange {
    /// Start of the range (inclusive).
    pub start: Timestamp,
    /// End of the range (inclusive).
    pub end: Timestamp,
}

impl TimestampRange {
    /// Create a new timestamp range.
    pub fn new(start: Timestamp, end: Timestamp) -> Result<Self> {
        if start > end {
            return Err(Error::validation(
                "range start must be before or equal to end",
            ));
        }
        Ok(Self { start, end })
    }

    /// Create a range from a center point and duration in both directions.
    pub fn centered(center: Timestamp, radius: Duration) -> Self {
        Self {
            start: center - radius,
            end: center + radius,
        }
    }

    /// Check if a timestamp is within this range (inclusive).
    pub fn contains(&self, ts: &Timestamp) -> bool {
        *ts >= self.start && *ts <= self.end
    }

    /// Check if this range overlaps with another.
    pub fn overlaps(&self, other: &TimestampRange) -> bool {
        self.start <= other.end && other.start <= self.end
    }

    /// Get the duration of this range.
    pub fn duration(&self) -> Duration {
        self.end.duration_since(&self.start)
    }

    /// Expand the range to include a timestamp.
    pub fn expand_to_include(&mut self, ts: Timestamp) {
        if ts < self.start {
            self.start = ts;
        }
        if ts > self.end {
            self.end = ts;
        }
    }

    /// Get the intersection of two ranges, if any.
    pub fn intersection(&self, other: &TimestampRange) -> Option<TimestampRange> {
        let start = self.start.max(other.start);
        let end = self.end.min(other.end);
        if start <= end {
            Some(TimestampRange { start, end })
        } else {
            None
        }
    }
}

impl fmt::Display for TimestampRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} to {}", self.start, self.end)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn test_timestamp_now() {
        let ts = Timestamp::now();
        assert!(ts.as_unix() > 0);
    }

    #[test]
    fn test_timestamp_from_unix() {
        let ts = Timestamp::from_unix(1609459200); // 2021-01-01 00:00:00 UTC
        assert_eq!(ts.as_unix(), 1609459200);
    }

    #[test]
    fn test_timestamp_from_unix_nanos() {
        let ts = Timestamp::from_unix_nanos(1609459200, 123_456_789);
        assert_eq!(ts.as_unix(), 1609459200);
        assert_eq!(ts.as_nanos(), 123_456_789);
    }

    #[test]
    fn test_timestamp_rfc3339() {
        let ts = Timestamp::from_unix(1609459200);
        let s = ts.to_rfc3339();
        assert!(s.starts_with("2021-01-01"));
        let parsed = Timestamp::from_rfc3339(&s).unwrap();
        assert_eq!(ts, parsed);
    }

    #[test]
    fn test_timestamp_add_sub() {
        let ts = Timestamp::from_unix(1000);
        let later = ts + Duration::from_secs(100);
        assert_eq!(later.as_unix(), 1100);
        let earlier = ts - Duration::from_secs(100);
        assert_eq!(earlier.as_unix(), 900);
    }

    #[test]
    fn test_timestamp_duration_since() {
        let ts1 = Timestamp::from_unix(1000);
        let ts2 = Timestamp::from_unix(2000);
        let dur = ts2.duration_since(&ts1);
        assert_eq!(dur, Duration::from_secs(1000));
    }

    #[test]
    fn test_timestamp_range() {
        let start = Timestamp::from_unix(1000);
        let end = Timestamp::from_unix(2000);
        let range = TimestampRange::new(start, end).unwrap();
        assert!(range.contains(&Timestamp::from_unix(1500)));
        assert!(!range.contains(&Timestamp::from_unix(500)));
        assert!(!range.contains(&Timestamp::from_unix(2500)));
    }

    #[test]
    fn test_timestamp_range_invalid() {
        let start = Timestamp::from_unix(2000);
        let end = Timestamp::from_unix(1000);
        let result = TimestampRange::new(start, end);
        assert!(result.is_err());
    }

    #[test]
    fn test_timestamp_range_centered() {
        let center = Timestamp::from_unix(1000);
        let range = TimestampRange::centered(center, Duration::from_secs(100));
        assert_eq!(range.start.as_unix(), 900);
        assert_eq!(range.end.as_unix(), 1100);
    }

    #[test]
    fn test_timestamp_range_overlaps() {
        let range1 =
            TimestampRange::new(Timestamp::from_unix(1000), Timestamp::from_unix(2000)).unwrap();
        let range2 =
            TimestampRange::new(Timestamp::from_unix(1500), Timestamp::from_unix(2500)).unwrap();
        assert!(range1.overlaps(&range2));

        let range3 =
            TimestampRange::new(Timestamp::from_unix(3000), Timestamp::from_unix(4000)).unwrap();
        assert!(!range1.overlaps(&range3));
    }

    #[test]
    fn test_timestamp_range_intersection() {
        let range1 =
            TimestampRange::new(Timestamp::from_unix(1000), Timestamp::from_unix(2000)).unwrap();
        let range2 =
            TimestampRange::new(Timestamp::from_unix(1500), Timestamp::from_unix(2500)).unwrap();
        let intersection = range1.intersection(&range2).unwrap();
        assert_eq!(intersection.start.as_unix(), 1500);
        assert_eq!(intersection.end.as_unix(), 2000);
    }

    #[test]
    fn test_timestamp_range_no_intersection() {
        let range1 =
            TimestampRange::new(Timestamp::from_unix(1000), Timestamp::from_unix(2000)).unwrap();
        let range2 =
            TimestampRange::new(Timestamp::from_unix(3000), Timestamp::from_unix(4000)).unwrap();
        assert!(range1.intersection(&range2).is_none());
    }

    #[test]
    fn test_timestamp_serialization() {
        let ts = Timestamp::from_unix(1609459200);
        let json = serde_json::to_string(&ts).unwrap();
        assert!(json.contains("2021-01-01"));
        let deserialized: Timestamp = serde_json::from_str(&json).unwrap();
        assert_eq!(ts, deserialized);
    }

    #[test]
    fn test_timestamp_range_serialization() {
        let range =
            TimestampRange::new(Timestamp::from_unix(1000), Timestamp::from_unix(2000)).unwrap();
        let json = serde_json::to_string(&range).unwrap();
        let deserialized: TimestampRange = serde_json::from_str(&json).unwrap();
        assert_eq!(range, deserialized);
    }
}
