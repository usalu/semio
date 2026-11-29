//! 📝️ Document editors of the norm app surface: the section ids. See [`super`]; the typed editors live in `🪟️visual-windows/🧾️properties`.

use super::*;

//#region 🔖️Render
/// 📜 Arrays and object maps at or above this length rely on host windowing (same path for both).
pub const NORM_LIST_VIRTUALIZE_THRESHOLD: usize = 64;

/// 🪪 Stable `TreeWindows` node key for a document path (`root` when empty).
pub fn inputs_section_id(path: &str) -> String {
    if path.is_empty() {
        "norm-inputs-root".into()
    } else {
        format!("norm-inputs-{path}")
    }
}
//#endregion 🔖️Render
