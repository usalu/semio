//! 🔍️ EN 1998 play app panel — the inspection tab: one computed check in full, chosen by the config's
//! `selected_check_id` (the only view state a norm app carries).

use semio_s_plugin_norm_compliance::NormHost;
use crate::En1998Family;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::{BuiltNode, PanelGroup, UiAssemblyResult, UiPublicationRevision};
use semio_s_artifact_norm_en1998_model::zero_paths;
use semio_s_plugin_norm_app_surface::stated_zero_field::{fields, StatedZeroField};
use semio_plugin::PanelTabDefinition;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_LABEL;

//#region 🔖️Constants
pub const BODY_INSPECTION: &str = "norm.en1998.play.inspection";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    semio_s_plugin_norm_app_surface::panel_definition(FRAMEWORK_PANEL_TAB_INSPECTION_ID, LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"), PanelGroup::Details, BODY_INSPECTION)
}
//#endregion 🔖️Definition

//#region 🔖️Render
pub fn render(host: &NormHost<En1998Family>, selected_check_id: Option<&str>, locale: semio_ui_locale::Locale, controller_id: Option<&'static str>) -> UiAssemblyResult<BuiltNode> {
    semio_s_plugin_norm_app_surface::render_inspection(host.report(), selected_check_id, locale, controller_id)
}

/// 0️⃣ The acceleration of 0 an author can state at the shown check, and every statement about the site at a check of the site.
pub fn stated_zero_fields(host: &NormHost<En1998Family>, selected_check_id: Option<&str>) -> Vec<StatedZeroField> {
    let (document, checks) = (host.document(), &host.report().checks);
    let check = selected_check_id.map_or_else(|| checks.first(), |id| checks.iter().find(|check| check.id == id));
    let about_site = check.is_some_and(|check| check.subject.path.starts_with("site."));
    fields(check, document.stated(), zero_paths(document.annex), |path| about_site && path.starts_with("site."))
}

/// ✏️ The inspection of a check with the fields that state its zeros below it.
pub fn with_stated_zeros(panel: BuiltNode, host: &NormHost<En1998Family>, selected_check_id: Option<&str>, locale: semio_ui_locale::Locale, revision: UiPublicationRevision) -> UiAssemblyResult<BuiltNode> {
    let mut parts = vec![panel];
    parts.extend(semio_s_plugin_norm_app_surface::stated_zero_field::render(stated_zero_fields(host, selected_check_id), locale, revision)?);
    if parts.len() == 1 {
        return parts.pop().ok_or_else(|| semio_s_plugin_norm_app_surface::ui_error("ui.node.children"));
    }
    semio_s_plugin_norm_app_surface::handcrafted_panels::stack(parts)
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
