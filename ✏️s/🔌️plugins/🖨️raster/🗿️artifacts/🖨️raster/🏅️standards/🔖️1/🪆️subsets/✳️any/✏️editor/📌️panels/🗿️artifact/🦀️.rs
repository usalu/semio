//! 📄️ Raster play app panel — the layer tree.
//!
//! 🪟️ The tree is VIRTUALISED, never paged: the section and every nested `Group` are window containers
//! that stamp the FULL `total` of their logical child list and materialise only the slice the host
//! asked for (`TreeWindows::for_body`, threaded in from the editor's `render`). There is no `+N` row
//! and no truncation — a closed group costs one stamped `total` and nothing else.
//!
//! 🥞️ Rows run from the top of the stack down, the reverse of document order. Every row carries the tree's reorder payload, and
//! a drop dispatches `moveLayer`; an empty group shows one drop row, because the tree contract drops only before or after a row.

use crate::config::RasterConfig;
use crate::terminology::RasterPlayLabels;
use semio_s_artifact_raster_raster_editor_session::empty_group_row_id;
use crate::{layer_row_id, raster_action, ui_label, ui_value_map, ui_value_text, RASTER_INTERACTION_DOMAIN, RASTER_INTERACTION_GRANULARITY, RASTER_PLAY_CONTROLLER_ID, RASTER_TREE_PREFIX};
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
use semio_plugin::UiFixedMap;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL;
use semio_ui_contract as ui;
use semio_framework_ui_row_thumbnail as thumbnail;
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;

//#region 🔖️Constants
pub const RASTER_PLAY_BODY_LAYERS: &str = "raster.play.layers";
const THUMBNAILS_PER_RENDER: usize = 32;

thread_local! {
    static THUMBNAILS: std::cell::RefCell<thumbnail::Cache> = const { std::cell::RefCell::new(thumbnail::Cache::new(256)) };
}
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
    EmptyGroup(&'a str),
}

fn layers_rows(document: &RasterDocument) -> Vec<LayersRow<'_>> {
    document.layers.iter().rev().map(LayersRow::Layer).collect()
}

/// 🧲️ The reorder payload a dragged row hands to `moveLayer`, and the mark that makes a row a drop target; a `group` row also takes rows inside.
fn reorder_data(layer_id: &str, group: bool) -> UiAssemblyResult<UiFixedMap<UiText>> {
    let json = semio_framework_pack_json::to_string(&semio_framework_pack_json::object([("layerId".into(), semio_framework_pack_json::Value::String(layer_id.into()))]));
    let mut data = UiFixedMap::default();
    data.try_insert(row_text(ui::TREE_ROW_REORDER_MIME, "raster drag type admission failed")?, row_text(&json, "raster drag payload admission failed")?).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "raster drag data admission failed"))?;
    if group { data.try_insert(row_text(ui::TREE_ROW_NEST_MIME, "raster drag type admission failed")?, row_text("", "raster drag payload admission failed")?).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "raster drag data admission failed"))?; }
    Ok(data)
}

/// 🕳️ The row standing for "inside" an empty group.
fn empty_group_item(group_id: &str, labels: &RasterPlayLabels) -> UiAssemblyResult<BuiltNode> {
    let row_id = empty_group_row_id(group_id);
    ui::tree_item(ui_label(labels.empty_group_drop.as_str())?)
        .try_id(&row_id)
        .map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "raster empty group row id admission failed"))?
        .drag_data(reorder_data(&row_id, false)?)
        .default_open(false)
        .try_build()
        .map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "raster empty group row admission failed"))
}

/// 🖼️ The cached picture of a pixel layer's own pixels, made while this render's budget lasts.
fn layer_thumbnail(layer: &RasterLayerNode, document: &RasterDocument, budget: &std::cell::Cell<usize>) -> Option<String> {
    let RasterLayerNode::Pixel { image_key: Some(key), .. } = layer else { return None };
    let asset = document.assets.get(key)?;
    let image = asset.local_owner::<SemioImageSnapshot>()?;
    let frame = image.frames.first()?;
    let mut left = budget.get();
    let url = THUMBNAILS.with_borrow_mut(|cache| cache.resolve(&asset.child_id, &mut left, || thumbnail::render(&frame.rgba8, image.width as usize, image.height as usize)));
    budget.set(left);
    url
}

/// 🕹️ No per-row selection action and no argument map: the tree carries the ONE `interactionSelect`
/// binding `.interaction_domain(...)?` stamps and this row declares only its `granularity`
/// (ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM).
///
/// 🪟️ Recursive: a `Group` is a windowed container of its own at every depth, so an expanded group
/// costs the first paint one slice instead of its whole subtree.
fn layer_tree_item(windows: &TreeWindows<'_>, layer: &RasterLayerNode, labels: &RasterPlayLabels, document: &RasterDocument, budget: &std::cell::Cell<usize>) -> UiAssemblyResult<BuiltNode> {
    let (description, icon_id) = match layer {
        RasterLayerNode::Pixel { .. } => (labels.pixel_layer.as_str(), "image"),
        RasterLayerNode::Group { .. } => (labels.group_layer.as_str(), "folder"),
        RasterLayerNode::Adjustment { .. } => (labels.adjustment_layer.as_str(), "sliders-horizontal"),
    };
    let protection=layer_protection(&document.layers,layer_node_id(layer)).expect("rendered layer belongs to the document");
    let (RasterLayerNode::Pixel { clipping, .. } | RasterLayerNode::Group { clipping, .. } | RasterLayerNode::Adjustment { clipping, .. }) = layer;
    let (description, icon_id) = if *clipping { (format!("{} · {description}", labels.clipping_mask.as_str()), "corner-down-right") } else { (description.to_owned(), icon_id) };
    let description=if protection.editable {description} else {format!("{description} · {}",labels.locked.as_str())};
    let description = if matches!(layer, RasterLayerNode::Pixel { alpha_locked: true, .. }) { format!("{description} · {}", labels.alpha_lock.as_str()) } else { description };
    let row_id = layer_row_id(layer);
    let item = ui::tree_item(ui_label(layer_name(layer))?)
        .try_id(&row_id)
        .map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "raster layer row id admission failed"))?
        .description(row_text(&description, "raster layer description admission failed")?)
        .icon(row_text(layer_thumbnail(layer, document, budget).as_deref().unwrap_or(icon_id), "raster layer icon admission failed")?)
        .granularity(row_text(RASTER_INTERACTION_GRANULARITY, "raster layer granularity admission failed")?)
        .draggable(protection.structural)
        .drag_data(reorder_data(&row_id, matches!(layer, RasterLayerNode::Group { .. }))?)
        .dimmed(!layer_visible(layer));
    let item = if protection.editable { renamable(item, layer_node_id(layer), layer_name(layer))? } else { item };
    match layer {
        RasterLayerNode::Group { children, .. } => {
            let rows: Vec<LayersRow<'_>> = if children.is_empty() { vec![LayersRow::EmptyGroup(layer_node_id(layer))] } else { children.iter().rev().map(LayersRow::Layer).collect() };
            tree_window_item(windows, item, &row_id, true, &rows, |row| layers_row(windows, row, labels, document, budget))
        }
        _ => item.default_open(false).try_build().map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "raster layer row admission failed")),
    }
}

/// ✏️ A `commit` binding is the tree's inline rename: the host replaces `value` (the stored name) with the typed one.
fn renamable(item: ui::TreeItemBuilder, layer_id: &str, name: &str) -> UiAssemblyResult<ui::TreeItemBuilder> {
    let (action, args) = raster_action("patchLayer", Some(ui_value_map([("layerId", ui_value_text(layer_id)?), ("field", ui_value_text("name")?), ("value", ui_value_text(name)?)])?))?;
    let failed = || PluginAssemblyError::new("ui.fixed-capacity", "raster layer rename admission failed");
    item.try_on_with(ui::Trigger::Commit, action, args.ok_or_else(failed)?).map_err(|_| failed())
}

fn layers_row(windows: &TreeWindows<'_>, row: &LayersRow<'_>, labels: &RasterPlayLabels, document: &RasterDocument, budget: &std::cell::Cell<usize>) -> UiAssemblyResult<BuiltNode> {
    match row {
        LayersRow::Layer(layer) => layer_tree_item(windows, layer, labels, document, budget),
        LayersRow::EmptyGroup(group_id) => empty_group_item(group_id, labels),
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
    let budget = std::cell::Cell::new(THUMBNAILS_PER_RENDER);
    PanelTreeBuilder::new(RASTER_TREE_PREFIX)?
        .window_section(windows, RASTER_TREE_PREFIX, Some(ui_label(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL)?), true, &rows, |row| layers_row(windows, row, labels, document, &budget))?
        .interaction_domain(RASTER_PLAY_CONTROLLER_ID, RASTER_INTERACTION_DOMAIN)?
        .drop_action(raster_action("moveLayer", None)?.0)
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
#[cfg(test)]
#[path = "🧪️tests/✏️rename/🦀️.rs"]
mod rename_tests;
//#endregion 🧪️Tests
