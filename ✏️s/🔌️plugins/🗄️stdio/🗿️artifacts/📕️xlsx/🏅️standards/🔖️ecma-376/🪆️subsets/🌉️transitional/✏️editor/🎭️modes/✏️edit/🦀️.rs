//! ✏️ Xlsx editor (ecma-376/🌉️transitional) — the `edit` mode: a single-window layout hosting one
//! revision-bound, windowed cell grid per worksheet.

use crate::editor::xlsx::standards::v_ecma_376::subsets::transitional::modes::edit::windows::main;
use semio_plugin::ModeDefinition;
use semio_plugin::WindowLayout;
use semio_ui_locale::LocalizedLabel;

pub const XLSX_TRANSITIONAL_EDIT_MODE_ID: &str = "edit";

//#region 🔖️Definition
/// 🧱️ Stitched into the editor manifest by `create_xlsx_transitional_editor` (subset root).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn definition() -> ModeDefinition {
    ModeDefinition { id: XLSX_TRANSITIONAL_EDIT_MODE_ID.into(), label: LocalizedLabel::native("Edit", "Bearbeiten"), icon_id: "pencil".into(), tools: semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::modes::edit::tool_refs(), layout_id: None, commands: Vec::new() }
}

/// 🪟️ One worksheet-grid window filling the whole canvas.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn layout() -> WindowLayout {
    semio_s_artifact_stdio_xlsx_base::worksheet_pin::windows::layout(&[semio_s_artifact_stdio_contract::editing::SNAPSHOT_DETAILS_WINDOW_KIND_ID, semio_s_artifact_stdio_contract::editing::SNAPSHOT_SOURCE_WINDOW_KIND_ID])
}
//#endregion 🔖️Definition
