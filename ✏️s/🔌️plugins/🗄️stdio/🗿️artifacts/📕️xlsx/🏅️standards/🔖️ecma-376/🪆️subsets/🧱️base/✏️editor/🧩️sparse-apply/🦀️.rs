//! 🧩 Funded physical worksheet edits over retained Store snapshot projections.
#[path = "sparse-preflight.rs"]
pub mod sparse_preflight;
#[path = "sparse-preflight-reply.rs"]
pub mod sparse_preflight_reply;
#[path = "sparse-undo.rs"]
pub mod sparse_undo;
#[path = "indexed-preflight.rs"]
pub mod indexed_preflight;

use semio_s_artifact_stdio_xlsx_base_worksheet_read::OriginalWorksheetRead;
