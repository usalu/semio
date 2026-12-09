//! 📄️ EN 1998 play app panel — the artifact tree: only the document's entity rows, groups and per-entity actions; the verdict and summary live in the checks window and the inspection panel.

use crate::modes::edit::windows::standard::standard;
use semio_s_plugin_norm_app_surface::StandardWindows;
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult};
use semio_s_plugin_norm_app_surface::{render_artifact_tree, NormSelection, OutlinerContext};
use semio_ui_locale::Locale;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL;

//#region 🔖️Constants
pub const BODY_ARTIFACT: &str = "norm.en1998.play.artifact";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    semio_s_plugin_norm_app_surface::panel_definition(FRAMEWORK_PANEL_TAB_ARTIFACT_ID, LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Dokument"), PanelGroup::Workbench, BODY_ARTIFACT)
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🗿️ The entity tree of the document, selection driven by the artifact's interaction domain.
pub fn render(host: &crate::Host, selection: &NormSelection, locale: Locale, controller_id: &'static str, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let state = selection.outliner_state_in(standard().interaction_domain());
    render_artifact_tree(&StandardWindows::tree(host), standard().collections(), Some(crate::field_meta::en1998_field_meta), &OutlinerContext { report: host.report(), locale, controller_id, windows, state: &state })
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
