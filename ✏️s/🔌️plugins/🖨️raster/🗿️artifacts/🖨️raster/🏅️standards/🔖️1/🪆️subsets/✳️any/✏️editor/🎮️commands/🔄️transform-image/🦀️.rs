//! 🔄️ Raster play app commands — `transform-image`: one change of a layer image's pixel grid from the editing menu — a
//! quarter turn, a resize or a crop. A host names the layer, the operation and its extent; the command builds ONE
//! parametric `transform-image` leaf — one edit, one history row whose operation and extent time travel edits. A grid
//! change moves the layer's pixels, so a session painting the mask is refused. The image is changed by the leaf on its
//! base, never by the host (design §17.2, ticket 26/09/30/NON-DESTRUCTIVE-HISTORY-EDITING).

use semio_s_artifact_raster_raster_mutations_pixels::change_layer_content::ChangeLayerContent;
use super::paint_stroke::rewrite_target_refusal;
use crate::config::{RasterConfig, RasterConfigMutation};
use semio_s_artifact_raster_raster_mutations_pixels::transform_image::{invariant, TransformImage as TransformImageLeaf};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_model::{find_layer, RasterLayerNode};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin};
use semio_framework_value_derive::{FromValue, ToValue};

/// 📐️ Adds one coverage span to exclusive pixel bounds without walking its pixels.
pub fn accumulate_selection_bounds(bounds: &mut Option<(u32, u32, u32, u32)>, width: u32, start: u32, length: u32, coverage: u32) -> Result<(), &'static str> {
    if width == 0 || length == 0 || coverage > 255 { return Err("Invalid selection span"); }
    if coverage == 0 { return Ok(()); }
    let last = start.checked_add(length - 1).ok_or("Selection span overflow")?;
    let (first_y, last_y) = (start / width, last / width);
    let (left, right) = if first_y == last_y { (start % width, last % width + 1) } else { (0, width) };
    let bottom = last_y.checked_add(1).ok_or("Selection span overflow")?;
    *bounds = Some(match *bounds { Some((x, y, r, b)) => (x.min(left), y.min(first_y), r.max(right), b.max(bottom)), None => (left, first_y, right, bottom) });
    Ok(())
}

/// 🔄️ One grid change as both hosts dispatch it: the layer, the operation, the crop origin, the resize or crop extent
/// and the resize sampling — zero and false where the operation has none.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "transform-image")]
pub struct TransformImage {
    pub layer_id: String,
    pub operation: String,
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub bilinear: bool,
    pub press: Option<String>,
}

/// 📐️ Resolves an Inspector grid operation against its admitted configuration snapshot.
pub fn resolve_configured_grid(payload: &mut TransformImage, config: &RasterConfig) {
    match payload.operation.as_str() {
        "resizeFromGrid" => { payload.operation.truncate(6); payload.x = 0; payload.y = 0; payload.width = config.image_grid.width; payload.height = config.image_grid.height; payload.bilinear = config.image_grid.bilinear; }
        "cropFromGrid" => { payload.operation.truncate(4); payload.x = config.image_grid.x; payload.y = config.image_grid.y; payload.width = config.image_grid.width; payload.height = config.image_grid.height; payload.bilinear = false; }
        _ => {}
    }
}

/// ✂️ Resolves `cropToSelection` into the crop window bounding the session's covered pixels on this layer, as the
/// retained producer does span by span; refused without a selection, a covered pixel or a matching image extent.
fn resolve_selection_crop(payload: &mut TransformImage, document: &RasterSnapshot, config: &RasterConfig) -> Result<(), Fault> {
    if payload.operation != "cropToSelection" {
        return Ok(());
    }
    let refused = |code: &'static str| Fault::new(FaultOrigin::App, FaultCode::new(code), "The selection cannot bound a crop.");
    let selection = config.pixel_selection.as_ref().filter(|selection| selection.layer_id == payload.layer_id && selection.target == config.paint_target).ok_or_else(|| refused("raster.selection.empty"))?;
    let Some(RasterLayerNode::Pixel { image_key, .. }) = find_layer(&document.layers, &payload.layer_id) else { return Err(refused("raster.transform.invalid")) };
    selection.validate_current(document, image_key.as_deref())?;
    let mut bounds = None;
    for span in (0..selection.spans.len()).filter_map(|index| selection.spans.get(index)) {
        accumulate_selection_bounds(&mut bounds, selection.width, span.start, span.length, span.coverage).map_err(|_| refused("raster.transform.invalid"))?;
    }
    let (left, top, right, bottom) = bounds.ok_or_else(|| refused("raster.selection.empty"))?;
    payload.operation.truncate(4);
    (payload.x, payload.y, payload.width, payload.height, payload.bilinear) = (left, top, right - left, bottom - top, false);
    Ok(())
}

/// 🧱️ The one leaf a grid change means on `document` under the session `config`, refused (zero trace) when the session
/// paints the mask, when the layer cannot take it — no such layer, a hidden or locked one, a layer without pixels — or
/// when the operation or its extent is not one the leaf admits.
pub fn transform_image_leaf(payload: &TransformImage, document: &RasterSnapshot, config: &RasterConfig) -> Result<RasterMutation, Fault> {
    if config.paint_target != "pixels" {
        return Err(Fault::new(FaultOrigin::App, FaultCode::new("raster.transform.pixels-only"), "A rotation, resize or crop changes a layer's pixel grid; switch the edit target to pixels."));
    }
    rewrite_target_refusal(&payload.layer_id, document, config).map_or(Ok(()), Err)?;
    let mut resolved = payload.clone();
    resolve_configured_grid(&mut resolved, config);
    resolve_selection_crop(&mut resolved, document, config)?;
    let leaf = TransformImageLeaf { layer_id: resolved.layer_id, operation: resolved.operation, x: resolved.x, y: resolved.y, width: resolved.width, height: resolved.height, bilinear: resolved.bilinear };
    invariant(&leaf).map_err(|(field, message)| Fault::new(FaultOrigin::App, FaultCode::new("raster.transform.invalid"), format!("{field}: {message}")))?;
    Ok(RasterMutation::TransformImage(leaf))
}

/// 🔄️ One grid change: ONE edit holding its leaf, or a refusal that leaves zero trace.
pub fn handle(payload: &TransformImage, doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    let leaf = transform_image_leaf(payload, doc.snapshot, cfg.snapshot)?;
    let cleared = ChangeLayerContent::cleared(doc.snapshot, &payload.layer_id).map(RasterMutation::ChangeLayerContent);
    Ok(Emit::mutations(cleared.into_iter().chain([leaf]).collect()))
}

//#region 🧪️Tests
//#endregion 🧪️Tests
