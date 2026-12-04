//! ↩️ Retained SpreadsheetML inverse staging and publication custody.

#[path = "../../drive.rs"]
mod drive;
#[path = "../../custody.rs"]
mod custody;

pub use custody::ScalarInverseCustody;
pub use drive::ScalarInverseDrive;

#[path = "../../cell-source.rs"]
mod cell_source;
pub use cell_source::*;

pub use semio_s_artifact_stdio_xlsx_base_replacement_revision::{ReplacementCellRevision, ReplacementCellSources, ReplacementRevisionScratch, ReplacementRevisionStep};

#[path = "../../replacement-projection.rs"]
mod replacement_projection;
pub use replacement_projection::ReplacementDiffBinding;

#[path = "../../replacement-frame.rs"]
mod replacement_frame;
pub use replacement_frame::{ReplacementDiffParts, frame_replacement_paid, replacement_frame_demand};

#[path = "../../replacement-draft.rs"]
mod replacement_draft;
pub use replacement_draft::{NumericReplacementDraftSources, ReplacementDraftInput, ReplacementDraftSources, StoreReplacementDraft};

#[path = "../../replacement-source.rs"]
mod replacement_source;
pub use replacement_source::{ReplacementMutationFields, SetCellReplacementSource, SetCellReplacementSources, project_replacement_sources, project_set_cell_replacement_sources, replacement_source_quote, set_cell_replacement_source_quote};

#[path = "../../replacement-source-replay.rs"]
mod replacement_source_replay;
pub use replacement_source_replay::{SetCellProjectionReceipt, set_cell_projection_action_quote, project_set_cell_action, recover_set_cell_action, SelectedCellProjection, SelectedCellProjectionReceipt, selected_cell_projection_action_quote, project_selected_cell_action, recover_selected_cell_action, quote_replacement_draft_from_roots, quote_replacement_equality_from_roots, reborrow_set_cell_sources};

#[path = "../../replacement-coordinate.rs"]
mod replacement_coordinate;
pub use replacement_coordinate::{ReplacementCoordinateStep, ReplacementCoordinates};

#[path = "../../original-direct-cell-value.rs"]
mod original_direct_cell_value;
pub use original_direct_cell_value::{OriginalDirectCellStep, OriginalDirectCellValue};

#[path = "../../replacement-inverse-frame.rs"]
mod replacement_inverse_frame;
pub use replacement_inverse_frame::{ReplacementInverseFrame, ReplacementInverseParts, ReplacementInverseRow};

#[path = "../../store-array-membership.rs"]
mod store_array_membership;
pub use store_array_membership::{StoreCellArrayMembership, StoreCellArrayStep};

pub use semio_s_artifact_stdio_xlsx_base_replacement_equality::StoreReplacementEquality;

#[path = "../../replacement-selection.rs"]
mod replacement_selection;
pub use replacement_selection::{ReplacementSelectionSources, ReplacementSelectionStep, StoreReplacementSelection};

#[path = "../../numeric-replacement-layout.rs"]
mod numeric_replacement_layout;
pub use numeric_replacement_layout::NumericReplacementLayout;
use numeric_replacement_layout::DirectCellContent;

#[path = "../../replacement-original.rs"]
mod replacement_original;
pub use replacement_original::StoreOriginalCellCapture;

#[path = "../../numeric-replacement-cell.rs"]
mod numeric_replacement_cell;
pub use numeric_replacement_cell::NumericReplacementCell;

#[path = "../../replacement-inverse-draft.rs"]
mod replacement_inverse_draft;
pub use replacement_inverse_draft::{ReplacementInverseSources, StoreReplacementInverseDraft};
