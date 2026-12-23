//! 🔍️ GIS map viewer — the read-only details panel: the map's extents and the selected feature.

use crate::viewer::gismap::modes::view::windows::map;
use crate::GisMapSnapshot;
use semio_framework_value::DslValue;
use semio_plugin::{surface_name, tree_item_desc, ui_node_list, PanelGroup, PanelTabDefinition, PanelTabKind, PanelTreeBuilder, FRAMEWORK_PANEL_TAB_INSPECTION_ID, FRAMEWORK_PANEL_TAB_INSPECTION_LABEL};
use semio_ui_locale::{Locale, LocalizedLabel};

pub const BODY_KEY: &str = "gis2d.view.inspection";

pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition { kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_INSPECTION_ID.into()), label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"), group: PanelGroup::Details, body_key: Some(BODY_KEY.into()), children: Vec::new() }
}

fn label(text: &str) -> semio_plugin::UiAssemblyResult<semio_ui_contract::Label> {
    semio_ui_contract::Label::try_from(text).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "GIS viewer label admission failed"))
}

/// 📋️ The `(row, English, German, value)` facts of the feature `id`: id, kind, then its label and coordinates when the payload has them.
pub fn feature_facts(document: &GisMapSnapshot, id: &str, locale: Locale) -> Vec<(&'static str, &'static str, &'static str, String)> {
    let Some(kind) = map::feature_kind(document, id) else { return Vec::new() };
    let data = document.positions.iter().chain(&document.routes).chain(&document.regions).find(|feature| feature.id == id).map(|feature| &feature.data);
    let text = |key: &str| data.and_then(|data| data.get(key)).and_then(DslValue::as_str).map(str::to_string);
    let number = |key: &str| data.and_then(|data| data.get(key)).and_then(DslValue::as_f64).filter(|value| value.is_finite()).map(|value| value.to_string());
    let kind = match kind {
        "position" => surface_name(locale, "Position", "Position"),
        "route" => surface_name(locale, "Route", "Route"),
        _ => surface_name(locale, "Region", "Region"),
    };
    [
        ("id", "Feature", "Objekt", Some(id.to_string())),
        ("kind", "Kind", "Art", Some(kind.to_string())),
        ("label", "Label", "Bezeichnung", text("label").or_else(|| text("name"))),
        ("longitude", "Longitude", "Längengrad", number("lon")),
        ("latitude", "Latitude", "Breitengrad", number("lat")),
    ]
    .into_iter()
    .filter_map(|(row, english, german, value)| value.map(|value| (row, english, german, value)))
    .collect()
}

pub fn render(document: &GisMapSnapshot, marks: &map::Marks, locale: Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let name = |english: &'static str, german: &'static str| label(surface_name(locale, english, german));
    let summary = ui_node_list([
        tree_item_desc("gis2d-view-inspector.positions", name("Positions", "Positionen")?, Some(document.positions.len().to_string())),
        tree_item_desc("gis2d-view-inspector.routes", name("Routes", "Routen")?, Some(document.routes.len().to_string())),
        tree_item_desc("gis2d-view-inspector.regions", name("Regions", "Regionen")?, Some(document.regions.len().to_string())),
        tree_item_desc("gis2d-view-inspector.selected", name("Selected", "Ausgewählt")?, Some(marks.selected.len().to_string())),
    ])?;
    let builder = PanelTreeBuilder::new("gis2d-view-inspector")?.section("gis2d-view-inspector.summary", Some(name("Map", "Karte")?), true, summary)?;
    let facts = marks.selected.first().map(|id| feature_facts(document, id, locale)).unwrap_or_default();
    if facts.is_empty() {
        return builder.build();
    }
    let mut rows = Vec::with_capacity(facts.len());
    for (row, english, german, value) in facts {
        rows.push(tree_item_desc(format!("gis2d-view-inspector.feature.{row}"), name(english, german)?, Some(value)));
    }
    builder.section("gis2d-view-inspector.feature", Some(name("Feature", "Objekt")?), true, ui_node_list(rows)?)?.build()
}
