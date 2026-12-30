//! ✏️ Note play app — the `edit` mode: the default two-window canvas layout (composite + navigator).

use crate::editor::note::modes::edit::windows::{composite, navigator};
use crate::editor::note::support::NOTE_AUTHORING_TOOLS;
use semio_plugin::{create_default_layout, Axis};
use semio_ui_locale::LocalizedLabel;
use semio_plugin::ModeDefinition;
use semio_plugin::WindowLayout;

pub const NOTE_PLAY_MODE_EDIT: &str = "edit";

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::note::create_note_app`.
pub fn definition() -> ModeDefinition {
    ModeDefinition { id: NOTE_PLAY_MODE_EDIT.into(), label: LocalizedLabel::native("Edit", "Bearbeiten"), icon_id: "pencil".into(), tools: NOTE_AUTHORING_TOOLS.iter().map(|(id, _, _, _)| (*id).into()).collect(), layout_id: None, commands: Vec::new() }
}

/// 🪟️ The app's default window layout — this mode is the app's `default_mode_id`, so its layout IS the
/// app-level `default_layout`.
pub fn layout() -> WindowLayout {
    create_default_layout(&[composite::NOTE_PLAY_WINDOW_COMPOSITE.into(), navigator::NOTE_PLAY_WINDOW_NAVIGATOR.into()], Axis::Horizontal, Some(&[0.72, 0.28]), Some(&["Canvas".into(), "Navigator".into()]))
}
//#endregion 🔖️Definition

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
