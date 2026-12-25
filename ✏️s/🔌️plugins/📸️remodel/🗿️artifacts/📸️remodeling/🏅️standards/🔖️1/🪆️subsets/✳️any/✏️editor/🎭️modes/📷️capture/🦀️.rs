//! 📷️ Remodeling play app — the `capture` mode: frame ingestion, with the filmstrip taking the lead.
//! Owns the Frames window.

use crate::editor::remodeling::modes::capture::windows::frames;
use crate::editor::remodeling::modes::model::windows::model;
use crate::editor::remodeling::modes::model::tools::reconstruction;
use semio_plugin::{create_default_layout, Axis};
use semio_plugin::create_named_layout;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::ModeDefinition;
use semio_plugin::NamedLayout;

pub const REMODELING_PLAY_MODE_CAPTURE: &str = "capture";
pub const REMODELING_PLAY_LAYOUT_CAPTURE: &str = "remodeling-capture";

//#region 🔖️Definition
pub fn definition() -> ModeDefinition {
    ModeDefinition { id: REMODELING_PLAY_MODE_CAPTURE.into(), label: LocalizedLabel::native("Capture", "Aufnahme"), icon_id: "camera".into(), tools: vec![reconstruction::TOOL_ID.into()], layout_id: None, commands: Vec::new() }
}

pub fn layout() -> NamedLayout {
    create_named_layout(
        REMODELING_PLAY_LAYOUT_CAPTURE,
        LocalizedLabel::native("Capture", "Aufnahme"),
        create_default_layout(&[frames::REMODELING_PLAY_WINDOW_FRAMES.into(), model::REMODELING_PLAY_WINDOW_MAIN.into()], Axis::Horizontal, Some(&[0.6, 0.4]), Some(&["Frames".into(), "Model".into()])),
        "builtin",
        Some("video".into()),
        None,
    )
}
//#endregion 🔖️Definition

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
