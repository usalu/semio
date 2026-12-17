//! 🎯️ Source-bound semantic selection for XLSX numeric batch edits.

#[path = "coordinate.rs"]
pub mod coordinate;

#[path = "worksheet-address.rs"]
pub mod worksheet_address;

mod effect;

#[path = "sparse-text.rs"]
pub mod sparse_text;

#[path = "numeric-value.rs"]
pub mod numeric_value;

#[path = "patch-coverage.rs"]
pub mod patch_coverage;

#[path = "array-coverage.rs"]
pub mod array_coverage;
