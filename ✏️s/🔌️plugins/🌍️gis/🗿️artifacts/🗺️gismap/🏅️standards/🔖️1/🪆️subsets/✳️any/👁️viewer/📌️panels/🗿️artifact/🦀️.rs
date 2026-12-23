//! 📄️ GIS map viewer — the read-only document tree: positions, routes and regions, virtualised and pickable.

use crate::viewer::gismap::modes::view::windows::map;
use crate::GisMapSnapshot;
use semio_s_artifact_gis_gismap_snapshot::MapFeature;
use semio_plugin::plugin_app_close_prelude::RowActionPlacement;
use semio_plugin::{row_action, row_target, surface_name, Buildable, HasBase, PanelGroup, PanelTabDefinition, PanelTabKind, PanelTreeBuilder, TreeWindows, FRAMEWORK_PANEL_TAB_ARTIFACT_ID, FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL};
use semio_ui_locale::{Locale, LocalizedLabel};

pub const BODY_KEY: &str = "gis2d.view.artifact";

pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition { kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()), label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Dokument"), group: PanelGroup::Workbench, body_key: Some(BODY_KEY.into()), children: Vec::new() }
}

fn admission() -> semio_plugin::PluginAssemblyError {
    semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "gis viewer feature row admission failed")
}

fn text(value: &str) -> semio_plugin::UiAssemblyResult<semio_plugin::UiText> {
    semio_plugin::UiText::try_from_str(value).ok_or_else(admission)
}

fn label(value: &str) -> semio_plugin::UiAssemblyResult<semio_ui_contract::Label> {
    semio_ui_contract::Label::try_from(value).map_err(|_| admission())
}

/// 🌿️ One pickable feature row keyed by its raw id; positions and routes also offer to focus the map on themselves.
fn feature_item(feature: &MapFeature, focusable: bool, locale: Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let item = semio_ui_contract::tree_item(label(&feature.id)?)
        .try_id(&feature.id)
        .map_err(|_| admission())?
        .icon(text("crosshair")?)
        .granularity(text("feature")?);
    if !focusable {
        return item.try_build().map_err(|_| admission());
    }
    let mut args = semio_plugin::UiMapBuilder::try_new().ok_or_else(admission)?;
    args.push("featureId".to_owned(), semio_plugin::UiValue::Text(text(&feature.id)?)).map_err(|_| admission())?;
    item.target(row_target(map::CONTROLLER_ID, Some(semio_plugin::UiValue::Map(args.finish())), None)?)
        .try_row_action(row_action("crosshair", surface_name(locale, "Focus", "Fokussieren"), map::FOCUS_FEATURE_ACTION_ID, RowActionPlacement::Row)?)
        .map_err(|(_, _)| admission())?
        .try_build()
        .map_err(|_| admission())
}

pub fn render(document: &GisMapSnapshot, windows: &TreeWindows<'_>, locale: Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let name = |english: &'static str, german: &'static str| label(surface_name(locale, english, german));
    PanelTreeBuilder::new("gis2d-view-document")?
        .window_section(windows, "gis2d-view-document.positions", Some(name("Positions", "Positionen")?), true, &document.positions, |feature| feature_item(feature, true, locale))?
        .window_section(windows, "gis2d-view-document.routes", Some(name("Routes", "Routen")?), false, &document.routes, |feature| feature_item(feature, true, locale))?
        .window_section(windows, "gis2d-view-document.regions", Some(name("Regions", "Regionen")?), false, &document.regions, |feature| feature_item(feature, false, locale))?
        .interaction_domain(map::CONTROLLER_ID, map::FEATURE_DOMAIN)?
        .build()
}
