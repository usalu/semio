//! 🏠️ Viewer photo preview cache.
pub const WINDOW_KIND_ID: &str = "remodeling-view-model";
fn accepts_window_kind(kind: &str) -> bool { kind == WINDOW_KIND_ID }
const WINDOW_KIND_MAX_LEN: usize = WINDOW_KIND_ID.len();
const SLOTS: usize = 8;
#[path = "🏠️preview-cache.rs"]
mod shared;
pub use shared::*;
