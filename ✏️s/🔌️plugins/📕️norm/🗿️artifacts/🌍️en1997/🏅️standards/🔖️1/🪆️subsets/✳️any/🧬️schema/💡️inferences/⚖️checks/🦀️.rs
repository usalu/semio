//! ⚖️ EN 1997 compliance checks: the clause-by-clause verification behind the compliance report.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_plugin_norm_compliance::incremental_evaluation::Scope;
use semio_s_plugin_norm_compliance::AnnexChoice;
use semio_s_artifact_norm_en1997_model::{En1997Snapshot, FoundationLoadCase, SoilLayer, SpreadFoundation};

//#region 🔖️ComplianceHelpers
use semio_s_plugin_norm_compliance::{CheckReport, CheckResult, CheckStatus, ClauseId, LocalizedCopy, Quantity, QuantityKind, Remedy, SubjectRef};

pub use semio_s_artifact_norm_en1997_checks_catalogue::*;
pub use semio_s_artifact_norm_en1997_checks_geotechnics::*;

pub use semio_s_artifact_norm_en1997_spec_trace as spec_trace;

#[path = "🔭️investigation-extent/🦀️.rs"]
pub mod investigation_extent;

#[path = "🏗️project-checks/🦀️.rs"]
mod project_checks;
pub use project_checks::*;

#[cfg(test)]
#[path = "🧪️tests/📚️demo-document/🦀️.rs"]
mod demo_document;

#[cfg(test)]
#[path = "🧪️tests/🧭️spec-trace/🦀️.rs"]
mod spec_trace_tests;

#[cfg(test)]
#[path = "🧪️tests/🎯️ground-derivation/🦀️.rs"]
mod ground_derivation_tests;

#[cfg(test)]
#[path = "🧪️tests/↔️tested-widths/🦀️.rs"]
mod tested_width_tests;

#[cfg(test)]
#[path = "🧪️tests/🛟️downdrag/🦀️.rs"]
mod downdrag_tests;

#[cfg(test)]
#[path = "🧪️tests/🏷️choice-labels/🦀️.rs"]
mod choice_label_tests;

#[cfg(test)]
#[path = "🧪️tests/📖️declared-reads/🦀️.rs"]
mod declared_reads_tests;

#[path = "🧮️units/🦀️.rs"]
mod units;
pub use units::*;

//#region 🏷️FieldMetadata
/// 🏷️ EN 1997 FieldSpec lookup — SI units + en/de labels (index wildcards via `[]`).
pub fn lookup_field_meta(path: &str) -> Option<semio_s_plugin_norm_app_surface_live_core::FieldSpec> {
    semio_s_plugin_norm_app_surface::case_input_field_meta(crate::catalogue::case_inputs::VOCABULARY, path).or_else(|| semio_s_plugin_norm_app_surface_live_core::lookup_norm_field_meta(field_table(), path))
}

pub use semio_s_artifact_norm_en1997_model::field_labels::field_table;
