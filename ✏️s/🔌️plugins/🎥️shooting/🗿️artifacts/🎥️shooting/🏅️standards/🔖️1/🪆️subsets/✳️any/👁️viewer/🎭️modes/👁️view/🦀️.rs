//! 👁️ Shooting viewer — the `view` mode: the read-only counterpart of the editor's two-window `edit` mode, the Scene
//! window beside the Drawing window.

use crate::viewer::shooting::modes::view::windows::{drawing, scene};
use semio_ui_locale::LocalizedLabel;
use semio_plugin::ModeDefinition;
use semio_plugin::{create_default_layout, Axis, WindowLayout};

pub const SHOOTING_VIEW_MODE_VIEW: &str = "view";

//#region 🔖️Definition
/// 🧱️ Stitched into the viewer manifest by `crate::viewer::shooting::create_shooting_viewer`.
pub fn definition() -> ModeDefinition {
    ModeDefinition { id: SHOOTING_VIEW_MODE_VIEW.into(), label: LocalizedLabel::native("View", "Ansicht"), icon_id: "eye".into(), tools: Vec::new(), layout_id: None, commands: Vec::new() }
}

/// 🪟️ The Scene window beside the Drawing window.
pub fn layout() -> WindowLayout {
    create_default_layout(&[scene::WINDOW_KIND_ID.into(), drawing::WINDOW_KIND_ID.into()], Axis::Horizontal, Some(&[0.5, 0.5]), Some(&["Scene".into(), "Drawing".into()]))
}
//#endregion 🔖️Definition
