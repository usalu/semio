//! ✏️ Layout play app — the `edit` mode: the only mode, laying out the Blueprint (authoring) and
//! Preview (read-only) surfaces side by side.

use crate::modes::edit::windows::{blueprint, preview};
use semio_plugin::{create_default_layout, Axis};
use semio_ui_locale::LocalizedLabel;
use semio_plugin::ModeDefinition;
use semio_plugin::ToolRef;
use semio_plugin::WindowLayout;

pub const LAYOUT_PLAY_MODE_EDIT: &str = "edit";

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `create_layout_app` (`🧱️create-layout-app`).
pub fn definition() -> ModeDefinition {
    ModeDefinition { id: LAYOUT_PLAY_MODE_EDIT.into(), label: LocalizedLabel::native("Edit", "Bearbeiten"), icon_id: "pencil".into(), tools: tools::LAYOUT_TOOLS.iter().map(|id| ToolRef::from(*id)).collect(), layout_id: None, commands: Vec::new() }
}

/// 🪟️ The app's default window layout — this mode is the app's `default_mode_id`, so its layout IS the
/// app-level `default_layout`.
pub fn layout() -> WindowLayout {
    create_default_layout(&[blueprint::LAYOUT_PLAY_WINDOW_BLUEPRINT.into(), preview::LAYOUT_PLAY_WINDOW_PREVIEW.into()], Axis::Horizontal, Some(&[0.55, 0.45]), Some(&["Blueprint".into(), "Preview".into()]))
}
//#endregion 🔖️Definition


//#region 🪢️TaxonomyMounts
#[path = "🛠️tools/🦀️.rs"]
pub mod tools;
#[path = "."]
pub mod windows {
    #[path = "🪟️windows/🎚️config-record/🦀️.rs"]
    pub mod config_record;
    #[path = "🪟️windows/📐️blueprint/🦀️.rs"]
    pub mod blueprint;
    #[path = "🪟️windows/👁️preview/🦀️.rs"]
    pub mod preview;
    #[path = "🪟️windows/🤚️pan/🦀️.rs"]
    pub mod pan;
    #[path = "🪟️windows/🔭️zoom/🦀️.rs"]
    pub mod zoom;
}
//#endregion 🪢️TaxonomyMounts
