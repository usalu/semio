//! 👁️ Block 5D viewer mode with read-only plan and world windows.

use crate::modes::view::windows::{board, world};
use semio_ui_locale::LocalizedLabel;
use semio_plugin::ModeDefinition;
use semio_plugin::WindowLayout;
use semio_plugin::{create_default_layout, Axis};

pub const BLOCK5D_VIEW_MODE_VIEW: &str = "view";

//#region 🔖️Definition
/// 🧱️ Stitched into the viewer manifest by `crate::viewer::block5d::create_block5d_viewer`.
pub fn definition() -> ModeDefinition {
    ModeDefinition { id: BLOCK5D_VIEW_MODE_VIEW.into(), label: LocalizedLabel::native("View", "Ansicht"), icon_id: "eye".into(), tools: Vec::new(), layout_id: None, commands: Vec::new() }
}

/// 🪟️ Gives the plan and world equal space.
pub fn layout() -> WindowLayout {
    create_default_layout(&[board::WINDOW_KIND_ID.into(), world::WINDOW_KIND_ID.into()], Axis::Horizontal, Some(&[0.5, 0.5]), None)
}
//#endregion 🔖️Definition

//#region 🪢️Mounts
#[path = "."]
pub mod windows {
    #[path = "🪟️windows/📋️board/🦀️.rs"]
    pub mod board;
    #[path = "🪟️windows/🌐️world/🦀️.rs"]
    pub mod world;
}
//#endregion 🪢️Mounts
