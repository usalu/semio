//! 🧰️ Raster editor scene helpers: the reset document effect, the controller and tree constants, the layer and mask row identifiers, the document sync and asset JSON, the scene projection and the UI value builders.

use crate::config::RasterConfig;
use semio_s_artifact_raster_raster_model::{RasterLayerNode, RASTER_DOCUMENT_SCHEMA};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_plugin::ActionDescriptor;
use semio_plugin::ActionFactory;
use pack::snapshot::ArtifactPack;
use semio_s_artifact_raster_raster_model::{RasterBlendMode, find_layer, layer_blend_mode, layer_node_id, layer_visible, locate_layer, require_layer_edit};
use semio_plugin::Fault;

/// 🧭️ Where a duplicate of layer `id` lands: next to its source, in the source coordinate frame, and only below an editable parent. Shared by the duplicate command and the inspection panel, which both ask the same question.
pub fn duplicate_layer_plan(document:&RasterSnapshot,id:&str)->Result<(Option<String>,usize),Fault> {
    let (parent,index)=locate_layer(&document.layers,id).ok_or_else(||Fault::from("raster-layer-not-found"))?;
    if let Some(parent)=&parent {require_layer_edit(&document.layers,parent,false).map_err(Fault::from)?;}
    Ok((parent,index+1))
}

/// 🌱️ Load effect for a whole document: example switches, JSON loads and imports replace the document through the
/// artifact's load path, never as mutation rows or history.
pub fn raster_reset_document_effect(document: &RasterSnapshot) -> semio_plugin::Effect {
    let pack = <RasterSnapshot as ArtifactPack>::encode_pack(document);
    let spr = ::semio_framework_async::poll::resolve_ready(store::os_store::text_format::empty_document_spr(&document.id.to_string(), RASTER_DOCUMENT_SCHEMA));
    semio_plugin::Effect::LoadDocument { pack, spr }
}

/// 🫳️ The adjacent normal-blend pair a merge-down of `layer_id` would bake: refuses unknown or lowest layers, backdrop-dependent siblings and protected layers. Shared by the merge-down command and the inspection panel, which both ask the same question.
pub fn merge_down_plan<'a>(document:&'a RasterSnapshot,layer_id:&str)->Result<(Option<String>,usize,&'a [RasterLayerNode]),Fault> {
    if layer_id.trim().is_empty()||layer_id.chars().count()>128 {return Err(Fault::from("raster.merge-target-invalid"));}
    let (parent,index)=locate_layer(&document.layers,layer_id).ok_or_else(||Fault::from("raster.merge-target-missing"))?;
    if index==0 {return Err(Fault::from("raster.merge-no-lower-layer"));}
    let siblings=match parent.as_deref().and_then(|id|find_layer(&document.layers,id)) {Some(RasterLayerNode::Group {children,..})=>children.as_slice(),_=>document.layers.as_slice()};
    let pair=&siblings[index-1..=index];
    if pair.iter().any(|layer|!layer_visible(layer)||layer_blend_mode(layer)!=RasterBlendMode::Normal||matches!(layer,RasterLayerNode::Adjustment {..})) {return Err(Fault::from("raster.merge-backdrop-dependent"));}
    for layer in pair {semio_s_artifact_raster_raster_model::require_layer_edit(&document.layers,layer_node_id(layer),true).map_err(Fault::from)?;}
    Ok((parent,index-1,pair))
}

//#region 🔖️Constants
pub const RASTER_PLAY_CONTROLLER_ID: &str = "s.raster.raster@1/*#editor";

/// 🌳️ Prefix for every layer-tree row id — shared by the document/masks panels and the `moveLayer`
/// command (which needs to decode a `target_row_id` back into a layer/group id). App-wide tree-encoding
/// concern, not artifact data, so it lives here rather than in any single panel.
pub const RASTER_TREE_PREFIX: &str = "raster-play-layers";

/// 🕹️ The single FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM interaction domain this app declares
/// (granularity `layer`, `HierarchyProvider::Topology`, method Pick) — the layer tree binds it and the
/// composite window references it.
pub const RASTER_INTERACTION_DOMAIN: &str = "layers";

pub const RASTER_INTERACTION_GRANULARITY: &str = "layer";
//#endregion 🔖️Constants

//#region 🔖️Document
/// 🌳️ Encodes a layer as its tree-row id — shared by the document/masks panels (which render rows) and
/// `moveLayer` (which decodes a drop target back into an id). More than one consumer, but this is UI row
/// encoding, not artifact data, so it stays app-level rather than in `crate::schema`.
pub fn layer_row_id(layer: &RasterLayerNode) -> String {
    semio_s_artifact_raster_raster_model::layer_node_id(layer).to_string()
}

/// 🕳️ The drop row an empty group shows; the tree contract drops only before or after a row, so this row stands for "inside".
pub const RASTER_EMPTY_GROUP_ROW_SUFFIX: &str = ":empty";

pub fn empty_group_row_id(group_id: &str) -> String {
    format!("{group_id}{RASTER_EMPTY_GROUP_ROW_SUFFIX}")
}

pub fn mask_row_id(target_id: &str) -> String {
    format!("{RASTER_TREE_PREFIX}.mask.{target_id}")
}

pub use semio_s_artifact_raster_raster_io::{document_sync_json, assets_json_from_document, publish_raster_scene};

/// 🖌️ The gradient and retouch settings both paint hosts read, the stops already resolved against the session colours.
fn paint_tools(runtime: &RasterConfig) -> semio_plugin::Paint2dPaintTools {
    semio_plugin::Paint2dPaintTools {
        gradient_shape: runtime.paint_tools.gradient_shape.clone(),
        gradient_dither: runtime.paint_tools.gradient_dither,
        gradient_stops: crate::config::resolved_gradient_stops(runtime).into_iter().map(|(at, color)| semio_plugin::Paint2dGradientStop { at, color: format!("#{:08x}", u32::from_be_bytes(color)) }).collect(),
        tonal_range: runtime.paint_tools.tonal_range.clone(),
        shape_kind: runtime.paint_tools.shape_kind.clone(),
        shape_sides: runtime.paint_tools.shape_sides,
        magic_contiguous: runtime.paint_tools.magic_contiguous,
        eyedropper_sample_all: runtime.paint_tools.eyedropper_sample_all,
        eyedropper_sample_size: runtime.paint_tools.eyedropper_sample_size,
    }
}

#[path = "🔤️text-edit/🦀️.rs"]
mod text_edit;
pub use text_edit::text_overlay;

/// 🎞️ The composite and navigator read the same document, session style and framework selection.
pub fn raster_scene(document: &RasterSnapshot, runtime: &RasterConfig, active_utility: &str, view_mode: &str, selected_ids: &[String], hovered_id: Option<&str>) -> semio_plugin::Paint2dScene {
    semio_plugin::Paint2dScene { assets_json: assets_json_from_document(document), ..raster_spine(document, runtime, active_utility, view_mode, selected_ids, hovered_id) }
}

/// 🦴️ [`raster_scene`] with an empty assets lane, which [`publish_raster_scene`] fills.
pub fn raster_spine(document: &RasterSnapshot, runtime: &RasterConfig, active_utility: &str, view_mode: &str, selected_ids: &[String], hovered_id: Option<&str>) -> semio_plugin::Paint2dScene {
    semio_plugin::Paint2dScene {
        selection_cancellation:None, selection_merge: None, composite_window_id: None, composite_camera_json: None,
        document_sync_json: document_sync_json(document),
        assets_json: String::new(),
        camera_json: semio_framework_pack_json::to_json_string(&semio_s_artifact_raster_raster_model::RasterCamera::default()),
        selection_json: semio_framework_pack_json::to_json_string(&selected_ids.to_vec()),
        hovered_id: hovered_id.map(str::to_string),
        active_utility: active_utility.into(),
        brush_size: runtime.brush_size,
        brush_opacity: runtime.brush_opacity,
        brush_color: runtime.brush_color.clone(),
        brush_hardness: runtime.brush_hardness,
        paint_target:runtime.paint_target.clone(),
        mask_value:runtime.mask_value,
        fill_tolerance:runtime.fill_tolerance,
        editing_options:semio_plugin::Paint2dEditingOptions {filter_kind:runtime.filter_kind.clone(),filter_amount:runtime.filter_params().get("amount").and_then(semio_framework_value::DslValue::as_f64).unwrap_or(0.0),image_grid:semio_plugin::Paint2dImageGrid {x:runtime.image_grid.x,y:runtime.image_grid.y,width:runtime.image_grid.width,height:runtime.image_grid.height,bilinear:runtime.image_grid.bilinear},view_aids:semio_plugin::Paint2dViewAids {rulers:runtime.view_aids.rulers,grid:runtime.view_aids.grid,grid_spacing:runtime.view_aids.grid_spacing,guides:runtime.view_aids.guides,snapping:runtime.view_aids.snapping,auto_select:runtime.view_aids.auto_select},paint_tools:paint_tools(runtime)},
        pixel_selection_json:runtime.pixel_selection.as_ref().map(semio_framework_pack_json::to_json_string),
        view_mode: view_mode.into(),
        composite_viewport_json: None,
        text_edit: None,
        lanes: Vec::new(),
    }
}

/// 🎬️ Builds the semantic-UI action binding dispatched through the raster app's single controller — the
/// one call site every panel/window *node* goes through. Not for `WindowMeasure` chrome, which rides the
/// renderer's own [`ActionDescriptor`] record — see [`raster_measure_action`].
pub fn raster_action(action: &str, args: Option<semio_plugin::UiValue>) -> semio_plugin::UiAssemblyResult<(semio_plugin::ActionId, Option<semio_plugin::UiValue>)> {
    ActionFactory::new(RASTER_PLAY_CONTROLLER_ID).action(action, args)
}

/// 🎚️ Builds the window-chrome `ActionDescriptor` a [`WindowMeasure`] carries — the measure tree is a
/// renderer-side record, not a semantic-UI node, so it takes the descriptor verbatim rather than the
/// fixed-capacity `(ActionId, Option<UiValue>)` pair [`raster_action`] returns.
pub fn raster_measure_action(action: &str) -> ActionDescriptor {
    ActionDescriptor { controller_id: RASTER_PLAY_CONTROLLER_ID.into(), action: action.into(), args: None }
}

/// 🏷️ Admits one resolved raster string into the semantic UI contract's fixed-capacity label owner —
/// every panel/window label goes through here rather than the renderer's unbounded `Label`.
pub fn ui_label(value: impl AsRef<str>) -> semio_plugin::UiAssemblyResult<semio_ui_contract::Label> {
    semio_ui_contract::Label::try_from(value.as_ref().to_string()).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "raster UI label admission failed"))
}

/// 🧱️ Admits one fixed UI text action value without JSON staging.
pub fn ui_value_text(value: impl AsRef<str>) -> semio_plugin::UiAssemblyResult<semio_plugin::UiValue> {
    semio_plugin::UiText::try_from_str(value.as_ref()).map(semio_plugin::UiValue::Text).ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI text admission failed"))
}

/// 🔘️ Admits one boolean UI action value.
pub fn ui_value_bool(value: bool) -> semio_plugin::UiValue {
    semio_plugin::UiValue::Bool(value)
}

/// 🔢️ Admits one numeric UI action value.
pub fn ui_value_number(value: impl Into<f64>) -> semio_plugin::UiValue {
    semio_plugin::UiValue::Number(value.into())
}

/// 📚️ Admits one fixed UI list action value without dynamic staging.
pub fn ui_value_list(values: impl IntoIterator<Item = semio_plugin::UiValue>) -> semio_plugin::UiAssemblyResult<semio_plugin::UiValue> {
    let mut builder = semio_plugin::UiListBuilder::try_new().ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI list admission failed"))?;
    for value in values {
        builder.push(value).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI list item admission failed"))?;
    }
    Ok(semio_plugin::UiValue::List(builder.finish()))
}

/// 🗺️ Admits one ordered fixed UI map action value without JSON staging.
pub fn ui_value_map(values: impl IntoIterator<Item = (&'static str, semio_plugin::UiValue)>) -> semio_plugin::UiAssemblyResult<semio_plugin::UiValue> {
    let mut builder = semio_plugin::UiMapBuilder::try_new().ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI map admission failed"))?;
    for (key, value) in values {
        builder.push(key.to_owned(), value).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI map entry admission failed"))?;
    }
    Ok(semio_plugin::UiValue::Map(builder.finish()))
}
//#endregion 🔖️Document
