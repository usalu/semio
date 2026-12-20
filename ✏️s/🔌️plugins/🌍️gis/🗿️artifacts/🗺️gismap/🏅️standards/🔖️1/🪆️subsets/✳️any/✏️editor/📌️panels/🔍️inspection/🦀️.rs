//! 🔍️ GIS 2D play app panel — the inspector: map-view settings plus the selected layer's fields.

use crate::editor::gis2d::modes::edit::windows::map::config::{layer_visible, MapWindowConfig};
use crate::editor::gis2d::terminology::{gis2d_layer_label, Gis2dPlayLabels};
use crate::editor::gis2d::{ui_label, Gis2dInteractionSnapshot, GIS2D_FEATURE_GRANULARITY, GIS_MAP_LAYER_IDS};
use crate::{GisMapSnapshot, GIS_MAP_SCHEMA};
use semio_framework_value::{DslValue, Number};
use semio_ui_contract::UiText;
use semio_plugin::tree_item_desc;
use semio_plugin::ui_node_list;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_LABEL;

//#region 🔖️Constants
pub const GIS2D_PLAY_BODY_INSPECTION: &str = "gis2d.play.inspection";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_INSPECTION_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"),
        group: PanelGroup::Details,
        body_key: Some(GIS2D_PLAY_BODY_INSPECTION.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🕹️ The map-wide summary — schema, the document's own `positions`/`routes`/`regions` extents, the
/// visible-layer count and the selection size — plus the live `"features"` domain's detail rows: a `"layer"`
/// selection adds the picked layer's id/label/visibility, a `"feature"` selection adds the picked
/// feature's id and its document kind (position/route/region). `interaction` is the framework-owned
/// selection `ArtifactEditor::render_with_request_context` threads in (ticket
/// 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM); an empty domain renders the summary alone,
/// which is exactly what the interaction-less `render` twin shows.
pub fn render(document: &GisMapSnapshot, cfg: &MapWindowConfig, interaction: &Gis2dInteractionSnapshot, labels: &Gis2dPlayLabels) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let visible_count = GIS_MAP_LAYER_IDS.iter().filter(|(id, _, _)| layer_visible(cfg, id)).count();
    let items = ui_node_list([
        tree_item_desc("gis2d-play-inspector.schema", ui_label(labels.schema.as_str())?, Some(GIS_MAP_SCHEMA.into())),
        tree_item_desc("gis2d-play-inspector.positions-count", ui_label(labels.layer_positions.as_str())?, Some(document.positions.len().to_string())),
        tree_item_desc("gis2d-play-inspector.routes-count", ui_label(labels.layer_routes.as_str())?, Some(document.routes.len().to_string())),
        tree_item_desc("gis2d-play-inspector.regions-count", ui_label(labels.layer_regions.as_str())?, Some(document.regions.len().to_string())),
        tree_item_desc("gis2d-play-inspector.visible-count", ui_label(labels.layers_visible.as_str())?, Some(format!("{visible_count}/{}", GIS_MAP_LAYER_IDS.len()))),
        tree_item_desc("gis2d-play-inspector.selected-count", ui_label(labels.selected.as_str())?, Some(interaction.ids.len().to_string())),
    ])?;
    let builder = PanelTreeBuilder::new("gis2d-play-inspector")?.section("gis2d-play-inspector.summary", Some(ui_label(labels.map_layer.as_str())?), true, items)?;
    if let Some(layer) = interaction.selected_layer() {
        let layer_items = ui_node_list([
            tree_item_desc("gis2d-play-inspector.layer.id", ui_label(labels.map_layer.as_str())?, Some(layer.to_string())),
            tree_item_desc("gis2d-play-inspector.layer.label", ui_label(labels.feature.as_str())?, Some(gis2d_layer_label(layer, labels).to_string())),
            tree_item_desc("gis2d-play-inspector.layer.visible", ui_label(labels.visible.as_str())?, Some(layer_visible(cfg, layer).to_string())),
        ])?;
        return builder.section("gis2d-play-inspector.layer", Some(ui_label(labels.map_layer.as_str())?), true, layer_items)?.build();
    }
    let Some(feature) = (interaction.granularity == GIS2D_FEATURE_GRANULARITY).then(|| interaction.ids.first()).flatten() else { return builder.build() };
    let (kind, position) = selected_feature(document, feature);
    let read = |property| position.and_then(|data| data.get(property));
    let details = [
        ("gis2d-play-inspector.feature.label", labels.feature_label.as_str(), read("label").and_then(DslValue::as_str)
            .filter(|text| UiText::try_from_str(text).is_some()).map(str::to_owned)),
        ("gis2d-play-inspector.feature.longitude", labels.feature_longitude.as_str(), read("lon").and_then(coordinate_text)),
        ("gis2d-play-inspector.feature.latitude", labels.feature_latitude.as_str(), read("lat").and_then(coordinate_text)),
    ];
    let feature_items = ui_node_list([
        tree_item_desc("gis2d-play-inspector.feature.id", ui_label(labels.feature.as_str())?, Some(feature.clone())),
        tree_item_desc("gis2d-play-inspector.feature.kind", ui_label(labels.feature_kind.as_str())?, Some(kind.to_owned())),
    ].into_iter().chain(details.into_iter().filter_map(|(id, label, value)| {
        value.map(|value| tree_item_desc(id, ui_label(label)?, Some(value)))
    })))?;
    builder.section("gis2d-play-inspector.feature", Some(ui_label(labels.feature.as_str())?), true, feature_items)?.build()
}

/// 🗺️ Resolves the selected collection and, for positions, the exact payload.
fn selected_feature<'a>(document: &'a GisMapSnapshot, id: &str) -> (&'static str, Option<&'a DslValue>) {
    if let Some(position) = document.positions.iter().find(|feature| feature.id == id) {
        ("position", Some(&position.data))
    } else if document.routes.iter().any(|feature| feature.id == id) {
        ("route", None)
    } else if document.regions.iter().any(|feature| feature.id == id) {
        ("region", None)
    } else {
        ("unknown", None)
    }
}

/// 🔢️ Formats coordinates without widening integers to floating point.
fn coordinate_text(value: &DslValue) -> Option<String> {
    match value {
        DslValue::Number(Number::UInt(value)) => Some(value.to_string()),
        DslValue::Number(Number::Int(value)) => Some(value.to_string()),
        DslValue::Number(Number::Float(value)) if value.is_finite() => Some(value.to_string()),
        _ => None,
    }
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
