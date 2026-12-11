//! 🧮 Bounded workbook formula discovery and shared-reference evaluation.
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_plugin::retained_command::__job::{receive_original_retained_work, OriginalTurnFailure, StepContext};
use std::mem::size_of;
pub use semio_s_artifact_stdio_xlsx_base_workbook_source::workbook_source;
#[path = "../🧮️reference-work/sheet-target.rs"]
pub mod sheet_target;
#[path = "../🧮️reference-work/sheet-groups.rs"]
pub mod sheet_groups;
#[path = "../🧮️reference-work/workbook-continuation.rs"]
pub mod workbook_continuation;
#[path = "../🧮️reference-work/group-inventory.rs"]
pub mod group_inventory;
#[path = "../🧮️reference-work/workbook-inventory.rs"]
pub mod workbook_inventory;
#[path = "../🧮️reference-work/sheet-cells.rs"]
pub mod sheet_cells;
#[path = "../🧮️reference-work/formula-cell.rs"]
pub mod formula_cell;
#[path = "../🧮️reference-work/shared-master.rs"]
pub mod shared_master;
#[path = "../🧮️reference-work/shared-reference.rs"]
pub mod shared_reference;
#[path = "../🧮️reference-work/shared-preview.rs"]
pub mod shared_preview;
