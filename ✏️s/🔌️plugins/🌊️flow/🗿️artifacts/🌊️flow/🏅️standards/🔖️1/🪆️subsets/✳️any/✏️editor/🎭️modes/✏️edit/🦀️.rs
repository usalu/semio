//! ✏️ Flow play app — the `edit` mode: the default three-window authoring layout (graph + shape preview + compiled DSL).

use crate::editor::flow::editor_vocabulary::{FLOW_PLAY_WINDOW_MAIN, FLOW_PLAY_WINDOW_PREVIEW};
use crate::editor::flow::modes::edit::windows::{compiled, main};
use semio_plugin::{create_default_layout, Axis};
use semio_ui_locale::LocalizedLabel;
use semio_plugin::ModeDefinition;
use semio_plugin::WindowLayout;

pub const FLOW_PLAY_MODE_EDIT: &str = "edit";

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::flow::create_flow_app`.
pub fn definition() -> ModeDefinition {
    ModeDefinition { id: FLOW_PLAY_MODE_EDIT.into(), label: LocalizedLabel::native("Edit", "Bearbeiten"), icon_id: "pencil".into(), tools: Vec::new(), layout_id: None, commands: Vec::new() }
}

/// 🪟️ The app's default window layout — this mode is the app's `default_mode_id`, so its layout IS the
/// app-level `default_layout`.
pub fn layout() -> WindowLayout {
    create_default_layout(&[FLOW_PLAY_WINDOW_MAIN.into(), FLOW_PLAY_WINDOW_PREVIEW.into(), compiled::FLOW_PLAY_WINDOW_COMPILED.into()], Axis::Horizontal, Some(&[0.5, 0.3, 0.2]), Some(&["Flow".into(), "Preview".into(), "DSL".into()]))
}
//#endregion 🔖️Definition

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
