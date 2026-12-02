//! 📄️ Raster play app panel — the layer tree.
//!
//! 🪟️ The tree is VIRTUALISED, never paged: the section and every nested `Group` are window containers
//! that stamp the FULL `total` of their logical child list and materialise only the slice the host
//! asked for (`TreeWindows::for_body`, threaded in from the editor's `render`). There is no `+N` row
//! and no truncation — a closed group costs one stamped `total` and nothing else.

use crate::config::RasterConfig;
use crate::terminology::RasterPlayLabels;
use crate::{layer_row_id, ui_label, RASTER_INTERACTION_DOMAIN, RASTER_INTERACTION_GRANULARITY, RASTER_PLAY_CONTROLLER_ID, RASTER_TREE_PREFIX};
use semio_s_artifact_raster_raster_model::layer_name;
use semio_s_artifact_raster_raster_model::{layer_visible, layer_protection, layer_node_id};
use semio_s_artifact_raster_raster_model::RasterLayerNode;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot as RasterDocument;
use semio_plugin::{Buildable, HasBase};
use semio_plugin::tree_window_item;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiText;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL;
use semio_ui_contract as ui;

//#region 🔖️Constants
pub const RASTER_PLAY_BODY_LAYERS: &str = "raster.play.layers";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Dokument"),
        group: PanelGroup::Workbench,
        body_key: Some(RASTER_PLAY_BODY_LAYERS.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🖼️ Admits one fixed-capacity UI text for this panel's row chrome (icon keys, descriptions,
/// interaction granularities).
fn row_text(value: &str, stage: &'static str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", stage))
}

/// 🌳️ One row of the layer tree's single logical roster: the document's top-level layers, nothing
/// else. ONE windowed section over the whole roster. Creation, import, export and flattening are
/// whole-artifact commands (`addLayer`, `importPng`, `exportPng`, `flattenLayers`) declared in the
/// manifest and reached from the palette and menus, never tree rows.
enum LayersRow<'a> {
    Layer(&'a RasterLayerNode),
}

fn layers_rows(document: &RasterDocument) -> Vec<LayersRow<'_>> {
    document.layers.iter().map(LayersRow::Layer).collect()
}

/// 🕹️ No per-row selection action and no argument map: the tree carries the ONE `interactionSelect`
/// binding `.interaction_domain(...)?` stamps and this row declares only its `granularity`
/// (ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM).
///
/// 🪟️ Recursive: a `Group` is a windowed container of its own at every depth, so an expanded group
/// costs the first paint one slice instead of its whole subtree.
fn layer_tree_item(windows: &TreeWindows<'_>, layer: &RasterLayerNode, labels: &RasterPlayLabels, document: &RasterDocument) -> UiAssemblyResult<BuiltNode> {
    let (description, icon_id) = match layer {
        RasterLayerNode::Pixel { .. } => (labels.pixel_layer.as_str(), "image"),
        RasterLayerNode::Group { .. } => (labels.group_layer.as_str(), "folder"),
        RasterLayerNode::Adjustment { .. } => (labels.adjustment_layer.as_str(), "sliders-horizontal"),
    };
    let protection=layer_protection(&document.layers,layer_node_id(layer)).expect("rendered layer belongs to the document");
    let description=if protection.editable {description.to_owned()} else {format!("{description} · {}",labels.locked.as_str())};
    let row_id = layer_row_id(layer);
    let item = ui::tree_item(ui_label(layer_name(layer))?)
        .try_id(&row_id)
        .map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "raster layer row id admission failed"))?
        .description(row_text(&description, "raster layer description admission failed")?)
        .icon(row_text(icon_id, "raster layer icon admission failed")?)
        .granularity(row_text(RASTER_INTERACTION_GRANULARITY, "raster layer granularity admission failed")?)
        .draggable(protection.structural)
        .dimmed(!layer_visible(layer));
    match layer {
        RasterLayerNode::Group { children, .. } => tree_window_item(windows, item, &row_id, true, children, |child| layer_tree_item(windows, child, labels, document)),
        _ => item.default_open(false).try_build().map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "raster layer row admission failed")),
    }
}

/// 🕹️ `runtime` is unused now — layer selection/hover moved into the framework-owned `"layers"`
/// interaction domain (granularity `"layer"`, ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-
/// MECHANISM); `.interaction_domain(...)?` below stamps the one tree-level `interactionSelect` every
/// pick row dispatches through and has the framework stamp presence from `InteractionState`, replacing
/// the deleted `.selected()?`/`.highlighted()?`/`.selection_change()` calls (row ids ARE the domain's
/// ids — this tree is the sole consumer of the `"layers"` domain today).
pub fn render(document: &RasterDocument, _runtime: &RasterConfig, labels: &RasterPlayLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let rows = layers_rows(document);
    PanelTreeBuilder::new(RASTER_TREE_PREFIX)?
        .window_section(windows, RASTER_TREE_PREFIX, Some(ui_label(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL)?), true, &rows, |row| match row {
            LayersRow::Layer(layer) => layer_tree_item(windows, layer, labels, document),
        })?
        .interaction_domain(RASTER_PLAY_CONTROLLER_ID, RASTER_INTERACTION_DOMAIN)?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
