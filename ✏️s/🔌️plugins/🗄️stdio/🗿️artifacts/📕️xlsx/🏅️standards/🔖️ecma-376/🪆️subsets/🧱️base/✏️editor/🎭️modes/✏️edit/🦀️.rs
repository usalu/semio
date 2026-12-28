//! ✏️ Xlsx editor (ecma-376/🧱️base) — the `edit` mode: a single-window layout hosting one
//! revision-bound, windowed cell grid per worksheet.

use crate::editor::xlsx::standards::v_ecma_376::subsets::base::modes::edit::windows::main;
use semio_plugin::app::EditorBuilder;
use semio_plugin::ModeDefinition;
use semio_plugin::ToolDefinition;
use semio_plugin::ToolRef;
use semio_plugin::WindowLayout;
use semio_ui_locale::LocalizedLabel;

pub const XLSX_EDIT_MODE_ID: &str = "edit";
pub const SELECT_CELLS_TOOL_ID: &str = "selectCells";
pub const ARRAY_FORMULA_TOOL_ID: &str = "arrayFormula";

//#region 🔖️Definition
/// 🧱️ Stitched into the editor manifest by `create_xlsx_editor` (subset root).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn definition() -> ModeDefinition {
    ModeDefinition { id: XLSX_EDIT_MODE_ID.into(), label: LocalizedLabel::native("Edit", "Bearbeiten"), icon_id: "pencil".into(), tools: tool_refs(), layout_id: None, commands: Vec::new() }
}

/// 🛠️ The mode-wide tools of every edit mode in the order the tool bar offers them: cell selection first, then array formula creation.
pub fn tool_definitions() -> [ToolDefinition; 4] {
    [
        ToolDefinition { id: SELECT_CELLS_TOOL_ID.into(), label: LocalizedLabel::native("Select", "Auswählen"), icon_id: "mouse-pointer".into(), keys: Some("v".into()), run: None },
        ToolDefinition { id: ARRAY_FORMULA_TOOL_ID.into(), label: LocalizedLabel::native("Array formula", "Matrixformel"), icon_id: "sigma".into(), keys: Some("a".into()), run: None },
        ToolDefinition { id: crate::editor::xlsx::standards::v_ecma_376::subsets::base::find::view::TOOL_ID.into(), label: LocalizedLabel::native("Find", "Suchen"), icon_id: "search".into(), keys: None, run: None },
        ToolDefinition { id: crate::editor::xlsx::standards::v_ecma_376::subsets::base::find::view::GOTO_TOOL_ID.into(), label: LocalizedLabel::native("Go to cell", "Gehe zu Zelle"), icon_id: "crosshair".into(), keys: None, run: None },
    ]
}

/// 🛠️ Refers to {@link tool_definitions} from a mode.
pub fn tool_refs() -> Vec<ToolRef> {
    tool_definitions().iter().map(|tool| ToolRef::from(tool.id.as_str())).collect()
}

/// 🧱️ Declares the edit mode's tools and the cell commands every grid cell binds, shared by the Base, Strict and Transitional editors.
pub fn install(builder: EditorBuilder) -> EditorBuilder {
    main::with_cell_commands(tool_definitions().into_iter().fold(builder, |builder, tool| builder.tool(tool)))
}

/// 🪟️ One worksheet-grid window filling the whole canvas.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn layout() -> WindowLayout {
    crate::worksheet_pin::windows::layout(&[semio_s_artifact_stdio_contract::editing::SNAPSHOT_DETAILS_WINDOW_KIND_ID, semio_s_artifact_stdio_contract::editing::SNAPSHOT_SOURCE_WINDOW_KIND_ID])
}
//#endregion 🔖️Definition
