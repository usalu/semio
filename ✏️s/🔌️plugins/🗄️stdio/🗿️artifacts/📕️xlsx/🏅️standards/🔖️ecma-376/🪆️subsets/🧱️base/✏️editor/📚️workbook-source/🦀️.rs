//! 📚 Authenticated workbook discovery and insertion-view lookup for XLSX editing.
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError};
use semio_plugin::retained_command::__job::{receive_original_retained_work,OriginalTurnFailure,StepContext};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_commands::array_preview::NumericPreview;
use std::{mem::size_of,sync::Arc};

#[path = "workbook-entries.rs"]
pub mod workbook_entries;
#[path = "workbook-source.rs"]
pub mod workbook_source;
#[path = "insertion-lookup.rs"]
pub mod insertion_lookup;

#[cfg(test)]
#[path = "🧪️tests/🔬️discovery/🦀️.rs"]
mod discovery_laws;

pub use semio_s_artifact_stdio_xlsx_base_worksheet_source::{insertion_revision,OriginalWorksheetRead};
