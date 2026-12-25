//! 🔍️ Remodeling play app — the `analyze` mode: the reconstruction result beside the tabular report.
//! Owns the Report window.

use crate::editor::remodeling::modes::analyze::windows::report;
use crate::editor::remodeling::modes::model::windows::model;
use crate::editor::remodeling::modes::model::tools::reconstruction;
use semio_plugin::{create_default_layout, Axis};
use semio_plugin::create_named_layout;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::ModeDefinition;
use semio_plugin::NamedLayout;

pub const REMODELING_PLAY_MODE_ANALYZE: &str = "analyze";
pub const REMODELING_PLAY_LAYOUT_ANALYZE: &str = "remodeling-analyze";

//#region 🔖️Definition
pub fn definition() -> ModeDefinition {
    ModeDefinition { id: REMODELING_PLAY_MODE_ANALYZE.into(), label: LocalizedLabel::native("Analyze", "Analyse"), icon_id: "search".into(), tools: vec![reconstruction::TOOL_ID.into()], layout_id: None, commands: Vec::new() }
}

pub fn layout() -> NamedLayout {
    create_named_layout(
        REMODELING_PLAY_LAYOUT_ANALYZE,
        LocalizedLabel::native("Analyze", "Analyse"),
        create_default_layout(&[model::REMODELING_PLAY_WINDOW_MAIN.into(), report::REMODELING_PLAY_WINDOW_REPORT.into()], Axis::Horizontal, Some(&[0.6, 0.4]), Some(&["Model".into(), "Report".into()])),
        "builtin",
        Some("table-2".into()),
        None,
    )
}
//#endregion 🔖️Definition

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
