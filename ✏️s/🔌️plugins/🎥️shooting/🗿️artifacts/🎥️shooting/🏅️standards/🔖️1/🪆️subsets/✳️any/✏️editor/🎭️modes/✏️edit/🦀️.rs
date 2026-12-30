//! ✏️ Shooting play app — the `edit` mode: the default two-window studio layout (3D scene + drawing
//! preview).

use crate::editor::shooting::modes::edit::windows::{icon, scene};
use semio_plugin::{create_default_layout, Axis};
use semio_ui_locale::LocalizedLabel;
use semio_plugin::ModeDefinition;
use semio_plugin::WindowLayout;

pub const SHOOTING_PLAY_MODE_EDIT: &str = "edit";

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::shooting::create_shooting_app`.
pub fn definition() -> ModeDefinition {
    ModeDefinition { id: SHOOTING_PLAY_MODE_EDIT.into(), label: LocalizedLabel::native("Edit", "Bearbeiten"), icon_id: "pencil".into(), tools: Vec::new(), layout_id: None, commands: Vec::new() }
}

/// 🪟️ The app's default window layout — this mode is the app's `default_mode_id`, so its layout IS the
/// app-level `default_layout`. The preview spans the full width below the scene, so the side panels, which lie over
/// the left and right edges, never hide its centred drawing.
pub fn layout() -> WindowLayout {
    create_default_layout(&[scene::SHOOTING_PLAY_WINDOW_SCENE.into(), icon::SHOOTING_PLAY_WINDOW_ICON.into()], Axis::Vertical, Some(&[0.55, 0.45]), Some(&["Model".into(), "Drawing".into()]))
}
//#endregion 🔖️Definition

//#region 🧪️Tests

//#endregion 🧪️Tests
