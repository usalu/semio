//! 🔍️ VDI 3805 play app panel — the inspection tab: one computed check in full, chosen by the config's
//! `selected_check_id` (the only view state a norm app carries).

use semio_s_artifact_norm_vdi3805_model::{CatalogueProduct, SheetAttributes, ZERO_PATHS};
use semio_s_plugin_norm_app_surface::stated_zero_field::{fields, StatedZeroField};
use semio_s_plugin_norm_compliance::NormHost;
use crate::Vdi3805Family;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::{BuiltNode, PanelGroup, UiAssemblyResult, UiPublicationRevision};
use semio_plugin::PanelTabDefinition;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_LABEL;

//#region 🔖️Constants
pub const BODY_INSPECTION: &str = "norm.vdi3805.play.inspection";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    semio_s_plugin_norm_app_surface::panel_definition(FRAMEWORK_PANEL_TAB_INSPECTION_ID, LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"), PanelGroup::Details, BODY_INSPECTION)
}
//#endregion 🔖️Definition

//#region 🔖️Render
pub fn render(host: &NormHost<Vdi3805Family>, selected_check_id: Option<&str>, locale: semio_ui_locale::Locale, controller_id: Option<&'static str>) -> UiAssemblyResult<BuiltNode> {
    semio_s_plugin_norm_app_surface::render_inspection(host.report(), selected_check_id, locale, controller_id)
}

/// 0️⃣ The entries of 0 an author can state at the shown check, and the statements about its product: its own entry and the curves it uses. A curve no product uses is offered everywhere.
pub fn stated_zero_fields(host: &NormHost<Vdi3805Family>, selected_check_id: Option<&str>) -> Vec<StatedZeroField> {
    let (document, checks) = (host.document(), &host.report().checks);
    let check = selected_check_id.map_or_else(|| checks.first(), |id| checks.iter().find(|check| check.id == id));
    let product = check.and_then(|check| document.catalog.products.iter().find(|product| product.identity.article_number == check.subject.entity_id));
    let uses = |product: &CatalogueProduct, curve: &str| {
        let head = match &product.configuration.attributes {
            SheetAttributes::PumpHeating(pump) => pump.qh_curve_ref.as_deref(),
            _ => None,
        };
        head == Some(curve) || product.configuration.function_refs.iter().any(|id| id == curve)
    };
    let concerns = |path: &str| match path.split_once("[id=").and_then(|(list, rest)| Some((list, rest.split_once(']')?.0))) {
        Some(("curves", curve)) => product.is_some_and(|product| uses(product, curve)) || !document.catalog.products.iter().any(|product| uses(product, curve)),
        Some((_, id)) => product.is_some_and(|product| product.id == id),
        None => false,
    };
    fields(check, document.stated(), ZERO_PATHS, concerns)
}

/// ✏️ The inspection of a check with the fields that state its zeros below it.
pub fn with_stated_zeros(panel: BuiltNode, host: &NormHost<Vdi3805Family>, selected_check_id: Option<&str>, locale: semio_ui_locale::Locale, revision: UiPublicationRevision) -> UiAssemblyResult<BuiltNode> {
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
