//! Validation and normalization utilities for Maemstorm.
//!
//! Provides reusable validation primitives and normalization functions
//! that preserve original values.

pub mod normalization;
pub mod validation;

pub use normalization::{Normalization, NormalizedValue, normalize_string, normalize_url};
pub use validation::{
    ValidationError, ValidationResult, validate_entity, validate_identifier, validate_timestamp,
    validate_url,
};
