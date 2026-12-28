//! 🧮 Bounded workbook formula discovery and shared-reference evaluation.
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_plugin::retained_command::__job::{receive_original_retained_work, OriginalTurnFailure, StepContext};
use std::mem::size_of;
pub use semio_s_artifact_stdio_xlsx_base_workbook_source::{workbook_source, OriginalWorksheetRead};
#[path = "scope-owner.rs"]
mod scope_owner;
#[path = "sheet-target.rs"]
pub mod sheet_target;
#[path = "worksheet-path-owner.rs"]
pub mod worksheet_path_owner;
#[path = "worksheet-detached-target.rs"]
pub mod worksheet_detached_target;
#[path = "sheet-groups.rs"]
pub mod sheet_groups;
#[path = "workbook-continuation.rs"]
pub mod workbook_continuation;
#[path = "group-inventory.rs"]
pub mod group_inventory;
#[path = "workbook-inventory.rs"]
pub mod workbook_inventory;
#[path = "sheet-cells.rs"]
pub mod sheet_cells;
#[path = "formula-cell.rs"]
pub mod formula_cell;
#[path = "shared-master.rs"]
pub mod shared_master;
#[path = "shared-reference.rs"]
pub mod shared_reference;
#[path = "shared-preview.rs"]
pub mod shared_preview;
#[path = "formula-observation.rs"]
pub mod formula_observation;
#[path = "cache-fragments.rs"]
pub mod cache_fragments;
#[path = "cache-invalidation.rs"]
pub mod cache_invalidation;
#[path = "cache-inverse-alignment.rs"]
pub mod cache_inverse_alignment;
#[path = "sheet-inert-gate.rs"]
pub mod sheet_inert_gate;
#[path = "sheet-inert-owner.rs"]
pub mod sheet_inert_owner;
#[path = "workbook-inert-gate.rs"]
pub mod workbook_inert_gate;
#[path = "workbook-inert-owner.rs"]
pub mod workbook_inert_owner;
#[path = "owned-workbook.rs"]
pub mod owned_workbook;
#[path = "owned-worksheet.rs"]
pub mod owned_worksheet;
#[path = "owned-cells.rs"]
pub mod owned_cells;
#[path = "owned-formula-presence.rs"]
pub mod owned_formula_presence;
