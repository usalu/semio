//! 🧷 Original Store-read custody for a retained XLSX worksheet worker.
#[path = "anchor-retirement.rs"]
pub mod anchor_retirement;
#[path = "anchor-original.rs"]
pub mod anchor_original;
#[path = "anchor-staging.rs"]
pub mod anchor_staging;
#[path = "array-row-wrap.rs"]
pub mod array_row_wrap;
#[path = "sparse-diff-source.rs"]
pub mod sparse_diff_source;
#[path = "sparse-diff-plan.rs"]
pub mod sparse_diff_plan;
#[path = "sparse-worksheet-target.rs"]
pub mod sparse_worksheet_target;
#[path = "anchor-slot.rs"]
pub mod anchor_slot;
#[path = "array-creation-transfer.rs"]
pub mod array_creation_transfer;
#[path = "array-publication.rs"]
pub mod array_publication;
#[path = "inverse-revision.rs"]
pub mod inverse_revision;
#[path = "reference-literal.rs"]
pub mod reference_literal;
#[path = "reference-membership.rs"]
pub mod reference_membership;
#[path = "inverse-proved.rs"]
pub mod inverse_proved;
#[path = "inverse-address.rs"]
pub mod inverse_address;
pub use semio_s_artifact_stdio_xlsx_base_worksheet_read::{OriginalWorksheetRead, WorksheetReadCapture, WorksheetReadRetirement, effect, revision, future_birth, control, session, worksheet_cursor, preview_close, native_source};

#[path = "insertion-revision.rs"]
pub mod insertion_revision;

#[path = "workbook-source.rs"]
pub mod workbook_source;
#[path = "workbook-epoch-owned.rs"]
pub mod workbook_epoch_owned;
