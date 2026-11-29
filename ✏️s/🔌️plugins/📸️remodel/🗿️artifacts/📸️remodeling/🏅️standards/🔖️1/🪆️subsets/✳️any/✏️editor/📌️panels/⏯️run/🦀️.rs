//! ⏯️ Remodeling play app panel — the Run tab: the framework ToolRun panel for the reconstruction. Progress, steps,
//! the trace list and the start/pause/step/abort/finalize buttons are the framework panel's
//! (`📋️tool-run-contract.md` §2.5, §4.1); this tab never keeps run state of its own.

use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::FRAMEWORK_TOOL_RUN_BODY_KEY;

//#region 🔖️Constants
pub const REMODELING_PANEL_RUN_ID: &str = "remodeling.run";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition { kind: PanelTabKind::App(REMODELING_PANEL_RUN_ID.into()), label: LocalizedLabel::native("Run", "Lauf"), group: PanelGroup::Workbench, body_key: Some(FRAMEWORK_TOOL_RUN_BODY_KEY.into()), children: Vec::new() }
}
//#endregion 🔖️Definition
