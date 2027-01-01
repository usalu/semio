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
use semio_s_artifact_raster_raster_model::{layer_visible, layer_protection_at, layer_node_id};
use semio_s_artifact_raster_raster_model::RasterLayerNode;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot as RasterDocument;
use semio_plugin::{Buildable, HasBase};
use semio_plugin::tree_window_indexed_item;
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

//#region 🔖️Constants
pub const RASTER_PLAY_BODY_LAYERS: &str = "raster.play.layers";
const THUMBNAILS_PER_RENDER: usize = 32;

/// 🪪️ An exact committed image and document frontier for a paid preview.
pub type ThumbnailProjection = crate::thumbnail_work::session::ThumbnailProjection;

/// 🎯️ Already materialized rows use retained previews and nominate one missing image.
pub struct RowCandidateCapture<'a> {
    remaining: std::cell::Cell<usize>,
    row: std::cell::Cell<usize>,
    last_probed: std::cell::Cell<usize>,
    cached: &'a [Option<(usize, usize, &'a UiText)>],
    visible: std::cell::Cell<u128>,
}
impl<'a> RowCandidateCapture<'a> {
    pub const PROBES: usize = 128;

    pub fn new(cached: &'a [Option<(usize, usize, &'a UiText)>], probes: usize) -> Self {
        Self { remaining: std::cell::Cell::new(probes), row: Default::default(), last_probed: Default::default(), cached, visible: Default::default() }
    }

    pub fn row(&self) -> usize { self.row.get() }

    pub fn visible(&self) -> u128 { self.visible.get() }

    fn preview(&self, layer: &RasterLayerNode) -> Option<UiText> {
        let remaining = self.remaining.get();
        if remaining == 0 { return None; }
        self.remaining.set(remaining - 1);
        if !matches!(layer, RasterLayerNode::Pixel { image_key: Some(_), .. }) { return None; }
        let pointer = std::ptr::from_ref(layer) as usize;
        self.last_probed.set(pointer);
        if let Ok(index) = self.cached.binary_search_by_key(&pointer, |entry| entry.map_or(0, |(row, _, _)| row)) {
            let (_, slot, text) = self.cached[index].expect("only populated cached rows are presented");
            self.visible.set(self.visible.get() | (1u128 << slot));
            return Some(text.clone());
        }
        None
    }

    fn nominate(&self, layer: &RasterLayerNode) {
        let pointer = std::ptr::from_ref(layer) as usize;
        if self.row.get() == 0 && self.last_probed.get() == pointer { self.row.set(pointer); }
    }
}

/// 🖼️ One retained URI can be moved into its already-verified snapshot row.
pub struct RetainedThumbnail<'a> {
    pub row_pointer: usize,
    pub text: &'a std::cell::RefCell<Option<UiText>>,
}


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
fn layer_thumbnail(layer: &RasterLayerNode, document: &RasterDocument, budget: &std::cell::Cell<usize>, preview: Option<&ThumbnailProjection>, capture: Option<&RowCandidateCapture<'_>>, scan: bool) -> Option<String> {
    let RasterLayerNode::Pixel { image_key: Some(key), .. } = layer else { return None };
    let asset = document.assets.get(key)?;
    let image = semio_s_artifact_raster_raster_model::raster_asset_image_ref(asset)?;
    if let Some(capture) = capture.filter(|_| (1..=128).contains(&key.len()) && image.frames.first().is_some()) {
        capture.nominate(layer);
    }
    if let Some(cells) = preview.and_then(|preview| preview.cells_for(key)) { return Some(thumbnail::data_url(cells)); }
    if !scan { return None; }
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
fn layer_tree_item(windows: &TreeWindows<'_>, layer: &RasterLayerNode, labels: &RasterPlayLabels, document: &RasterDocument, budget: &std::cell::Cell<usize>, preview: Option<&ThumbnailProjection>, retained: Option<&RetainedThumbnail<'_>>, capture: Option<&RowCandidateCapture<'_>>, scan: bool, inherited_lock: bool) -> UiAssemblyResult<BuiltNode> {
    let cached_icon = capture.and_then(|capture| capture.preview(layer));
    let (description, icon_id) = match layer {
        RasterLayerNode::Pixel { .. } => (labels.pixel_layer.as_str(), "image"),
        RasterLayerNode::Group { .. } => (labels.group_layer.as_str(), "folder"),
        RasterLayerNode::Adjustment { .. } => (labels.adjustment_layer.as_str(), "sliders-horizontal"),
    };
    let protection = layer_protection_at(layer, inherited_lock);
    let (RasterLayerNode::Pixel { clipping, .. } | RasterLayerNode::Group { clipping, .. } | RasterLayerNode::Adjustment { clipping, .. }) = layer;
    let (description, icon_id) = if *clipping { (format!("{} · {description}", labels.clipping_mask.as_str()), "corner-down-right") } else { (description.to_owned(), icon_id) };
    let description=if protection.editable {description} else {format!("{description} · {}",labels.locked.as_str())};
    let description = if matches!(layer, RasterLayerNode::Pixel { alpha_locked: true, .. }) { format!("{description} · {}", labels.alpha_lock.as_str()) } else { description };
    let row_id = layer_row_id(layer);
    let icon = match cached_icon.or_else(|| match retained {
        Some(retained) if std::ptr::from_ref(layer) as usize == retained.row_pointer => retained.text.borrow_mut().take(),
        _ => None,
    }) {
        Some(icon) => icon,
        None => row_text(layer_thumbnail(layer, document, budget, preview, capture, scan).as_deref().unwrap_or(icon_id), "raster layer icon admission failed")?,
    };
    let item = ui::tree_item(ui_label(layer_name(layer))?)
        .try_id(&row_id)
        .map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "raster layer row id admission failed"))?
        .description(row_text(&description, "raster layer description admission failed")?)
        .icon(icon)
        .granularity(row_text(RASTER_INTERACTION_GRANULARITY, "raster layer granularity admission failed")?)
        .draggable(protection.structural)
        .drag_data(reorder_data(&row_id, matches!(layer, RasterLayerNode::Group { .. }))?)
        .dimmed(!layer_visible(layer));
    let item = if protection.editable { renamable(item, layer_node_id(layer), layer_name(layer))? } else { item };
    match layer {
        RasterLayerNode::Group { children, .. } => {
            tree_window_indexed_item(windows, item, &row_id, true, children.len().max(1), |index| {
                if children.is_empty() {
                    return empty_group_item(layer_node_id(layer), labels);
                }
                let child = &children[children.len() - 1 - index];
                layer_tree_item(windows, child, labels, document, budget, preview, retained, capture, scan, protection.inherited || protection.locked)
            })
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

/// 🕹️ `runtime` is unused now — layer selection/hover moved into the framework-owned `"layers"`
/// interaction domain (granularity `"layer"`, ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-
/// MECHANISM); `.interaction_domain(...)?` below stamps the one tree-level `interactionSelect` every
/// pick row dispatches through and has the framework stamp presence from `InteractionState`, replacing
/// the deleted `.selected()?`/`.highlighted()?`/`.selection_change()` calls (row ids ARE the domain's
/// ids — this tree is the sole consumer of the `"layers"` domain today).
pub fn render(document: &RasterDocument, runtime: &RasterConfig, labels: &RasterPlayLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    render_with_thumbnail(document, runtime, labels, windows, None, true)
}

/// 🖼️ Projects a certified thumbnail only against its exact committed frontier.
pub fn render_with_thumbnail(document: &RasterDocument, runtime: &RasterConfig, labels: &RasterPlayLabels, windows: &TreeWindows<'_>, preview: Option<&ThumbnailProjection>, scan: bool) -> UiAssemblyResult<BuiltNode> {
    render_with_previews(document, runtime, labels, windows, preview, None, None, scan)
}

/// 🧵️ Moves one already-paid URI into its matching visible layer row.
pub fn render_with_retained_uri(document: &RasterDocument, runtime: &RasterConfig, labels: &RasterPlayLabels, windows: &TreeWindows<'_>, retained: &RetainedThumbnail<'_>) -> UiAssemblyResult<BuiltNode> {
    render_with_previews(document, runtime, labels, windows, None, Some(retained), None, false)
}

/// 🎯️ Records the first actually rendered image row as an opaque address.
pub fn render_with_candidate(document: &RasterDocument, runtime: &RasterConfig, labels: &RasterPlayLabels, windows: &TreeWindows<'_>, retained: Option<&RetainedThumbnail<'_>>, capture: &RowCandidateCapture<'_>) -> UiAssemblyResult<BuiltNode> {
    render_with_previews(document, runtime, labels, windows, None, retained, Some(capture), false)
}

fn render_with_previews(document: &RasterDocument, _runtime: &RasterConfig, labels: &RasterPlayLabels, windows: &TreeWindows<'_>, preview: Option<&ThumbnailProjection>, retained: Option<&RetainedThumbnail<'_>>, capture: Option<&RowCandidateCapture<'_>>, scan: bool) -> UiAssemblyResult<BuiltNode> {
    let layers = &document.layers;
    let budget = std::cell::Cell::new(THUMBNAILS_PER_RENDER);
    PanelTreeBuilder::new(RASTER_TREE_PREFIX)?
        .window_indexed_section(windows, RASTER_TREE_PREFIX, Some(ui_label(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL)?), true, layers.len(), |index| {
            let layer = &layers[layers.len() - 1 - index];
            layer_tree_item(windows, layer, labels, document, &budget, preview, retained, capture, scan, false)
        })?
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
