//! 🧪️ Isolated composition of the candidate tape, classifier, decimal parser and driver.
#[path = "clipboard-decimal-candidate.rs"]
mod clipboard_decimal_candidate;
#[path = "clipboard-field-candidate.rs"]
mod clipboard_field_candidate;
#[path = "clipboard-field-driver-candidate.rs"]
mod clipboard_field_driver_candidate;
#[path = "🗑️generated/tape-read/read.rs"]
mod funded_rows;
use funded_rows::*;
use semio_framework_value::PagedList;
#[cfg(test)]
#[path = "clipboard-field-driver-law.rs"]
mod combined_law;

#[path = "clipboard-plan-routes-candidate.rs"]
mod clipboard_plan_routes_candidate;
#[path = "🗑️generated/clipboard-equality/compare.rs"]
mod clipboard_cell_comparison;
#[path = "clipboard-array-coverage-candidate.rs"]
mod clipboard_array_coverage_candidate;
#[cfg(test)]
#[path = "clipboard-array-coverage-law.rs"]
mod array_coverage_law;
