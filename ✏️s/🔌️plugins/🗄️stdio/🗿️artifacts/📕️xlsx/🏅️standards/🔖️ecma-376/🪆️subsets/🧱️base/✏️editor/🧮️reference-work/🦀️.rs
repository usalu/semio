//! 🔎 Bounded direct-reference evaluation on the original worksheet read.
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError};
use semio_plugin::retained_command::__job::{receive_original_retained_work,OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_commands::array_preview::{
    NumericPreview,
    numeric_reference::{ReferenceCursor,ReferenceStatus,lookup::{ReferenceLookup,ReferenceLocation,ReferenceLiteralCursor,ReferenceLiteral}},
    numeric_evaluator::{NumericEvaluator,NumericEvaluationStatus,NumericDirectSource},
};
use semio_s_artifact_stdio_xlsx_base_worksheet_source::{OriginalWorksheetRead,reference_membership::ReferenceMembership};
use std::{mem::size_of,sync::Arc};
use semio_s_artifact_stdio_xlsx_base_commands::array_preview::{range_expression::{RangeExpression,RangeExpressionStatus},range_expression_work::RangeExpressionWork};
use semio_s_artifact_stdio_xlsx_base_calculation::{NumericScalar,numeric_scalar_binary};


pub use semio_s_artifact_stdio_xlsx_base_direct_work::{DirectReferenceStep,DirectReferenceWork};
pub use semio_s_artifact_stdio_xlsx_base_destination_work::DestinationProof;

#[path = "stable-preview.rs"]
pub mod stable_preview;
#[path = "cell-owned-revision.rs"]
pub mod cell_owned_revision;
#[path = "cell-owned-work.rs"]
pub mod cell_owned_work;
#[path = "cache-address.rs"]
pub mod cache_address;
#[path = "owned-scalar-cache-update.rs"]
pub mod owned_scalar_cache_update;

#[path = "anchor-revision.rs"]
pub mod array_anchor_revision;

#[path = "range-destination.rs"]
pub mod range_destination;

#[path = "singleton-cache-work.rs"]
pub mod singleton_cache_work;

#[path = "cache.rs"]
pub mod cache;

#[path = "singleton.rs"]
pub mod singleton;

#[path = "cell-revision.rs"]
pub mod cell_revision;

#[path = "cache-mutation.rs"]
pub mod cache_mutation;

#[path = "successor-address.rs"]
pub mod successor_address;

#[path = "selected-formula-observation.rs"]
pub mod selected_formula_observation;



pub use semio_s_artifact_stdio_xlsx_base_workbook_formulas::{workbook_source, owned_workbook, owned_worksheet, owned_cells, owned_formula_presence, sheet_target, sheet_groups, workbook_continuation, group_inventory, workbook_inventory, sheet_cells, formula_cell, shared_master, shared_reference, shared_preview};
