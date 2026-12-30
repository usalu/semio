//! ✍️ ISO 16757 draft editing and validation for the derived text panels.

use semio_s_artifact_norm_iso16757_handcrafted as handcrafted;

#[path = "../📤️export-faults/✍️drafts/🦀️.rs"]
pub mod drafts;
#[path = "../📐️symbolic-draft/🦀️.rs"]
pub mod symbolic_draft;
#[path = "../🎯️selection-draft/🦀️.rs"]
pub mod selection_draft;
#[path = "../🔍️type5-evidence/🦀️.rs"]
pub mod type5_evidence;

/// 🔑️ Retains a finished draft panel node under its own stable key.
pub fn keyed(key: &str, mut node: semio_plugin::BuiltNode) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    node.key = semio_s_plugin_norm_app_surface::ui_text(key)?;
    Ok(node)
}
