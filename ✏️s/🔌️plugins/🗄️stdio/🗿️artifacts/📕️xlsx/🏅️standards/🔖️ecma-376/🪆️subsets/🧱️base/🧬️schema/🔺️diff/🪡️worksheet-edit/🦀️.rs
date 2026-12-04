//! 🪡 Physical worksheet edits borrow a small XML storage interface from the XLSX model.
pub use semio_s_artifact_stdio_xlsx_base_worksheet_foundation::sparse_swap;
pub use semio_s_artifact_stdio_xlsx_base_worksheet_foundation::indexed_insertion;
pub use semio_s_artifact_stdio_xlsx_base_worksheet_foundation::candidate_slot;

pub use semio_s_artifact_stdio_xlsx_base_worksheet_foundation::authored_insertion;
pub use semio_s_artifact_stdio_xlsx_base_worksheet_foundation::anchor_drive;
pub use semio_s_artifact_stdio_xlsx_base_worksheet_foundation::anchor_commit_sources;
#[path = "compound-sources.rs"]
mod compound_sources;
#[path = "commit-sources.rs"]
pub mod commit_sources;

pub use semio_s_artifact_stdio_xlsx_base_worksheet_foundation::swap_transaction;

pub use semio_s_artifact_stdio_xlsx_base_worksheet_foundation::sparse_diff_source;

#[path = "sparse-diff-frontier.rs"]
pub mod sparse_diff_frontier;

pub use semio_s_artifact_stdio_xlsx_base_worksheet_foundation::retained_part_index;

pub use semio_s_artifact_stdio_xlsx_base_worksheet_foundation::worksheet_root_name;

pub use semio_s_artifact_stdio_xlsx_base_worksheet_foundation::worksheet_path_name;

#[path = "commit-source-frontier.rs"]
pub mod commit_source_frontier;

#[path = "vacant-seed.rs"]
mod vacant_seed;

#[path = "candidate-frontier.rs"]
pub mod candidate_frontier;

#[path = "capture-receiver.rs"]
pub mod capture_receiver;

#[path = "capture-metadata.rs"]
pub mod capture_metadata;

pub use semio_s_artifact_stdio_xlsx_base_worksheet_foundation::{workbook_child_diff,workbook_root_plan,workbook_root_authority};
