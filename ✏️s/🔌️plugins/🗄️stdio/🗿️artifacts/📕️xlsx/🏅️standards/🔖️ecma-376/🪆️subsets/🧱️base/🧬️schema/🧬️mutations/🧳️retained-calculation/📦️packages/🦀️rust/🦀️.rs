//! 📚 Authenticates workbook calculation mutation inputs and frames their exact inverse.

pub use semio_s_artifact_stdio_xlsx_base_workbook_selection::workbook_children;

#[path = "../../workbook-selection.rs"]
pub mod workbook_selection;

#[path = "../../workbook-source.rs"]
pub mod workbook_source;

#[path = "../../semantic-frame.rs"]
mod semantic_frame;

pub use semantic_frame::{CalculationDecision, CalculationInverse};

#[path = "../../equality-bridge.rs"]
pub mod equality_bridge;

#[path = "../../draft-source.rs"]
pub mod draft_source;

#[path = "../../semantic-backing.rs"]
mod semantic_backing;

#[path = "../../semantic-copies.rs"]
mod semantic_copies;

#[path = "../../semantic-plan.rs"]
mod semantic_plan;

#[path = "../../semantic-producer.rs"]
mod semantic_producer;

#[path = "../../semantic-projections.rs"]
mod semantic_projections;

#[path = "../../semantic-drive.rs"]
mod semantic_drive;

#[path = "../../target-check.rs"]
mod target_check;

#[path = "../../semantic-refusal.rs"]
mod semantic_refusal;

#[path = "../../preparation.rs"]
mod preparation;

pub use preparation::{RetainedCalculation, RetainedCalculationMutation};

#[path = "../../resident.rs"]
mod resident;

pub use resident::ResidentCalculation;
