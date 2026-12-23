//! 🖌️ `retouchStroke` — one released clone, heal, smudge, dodge or burn stroke on the layer's pixels as one `retouch-stroke`
//! edit, with the session brush size, hardness and strength (its opacity), clipped to the pixel selection. The clone and heal
//! source point stays with the host; only its offset enters the edit.

use super::paint_refusal::{paint_target_refusal, raster_fault, selection};
use crate::config::{RasterConfig, RasterConfigMutation};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::RasterSelectionSpans;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_raster_raster_mutations_pixels::retouch_stroke::{invariant, RasterRetouch, RasterRetouchPath, RetouchStroke as RetouchLeaf};
use semio_framework_pixels_adjust::decode_path;

/// 🖌️ One released stroke: the brush kind, the source offset in pixels of clone and heal, the tonal range of dodge and burn
/// and the path's x and y columns in layer pixels, or instead of them `path`, its text pages (`decode_path`) from a host
/// whose action holds too few values for the columns.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "retouch-stroke")]
#[value(rename_all = "camelCase")]
pub struct RetouchStroke {
    pub layer_id: String,
    pub kind: String,
    pub offset_x: f64,
    pub offset_y: f64,
    pub range: String,
    pub xs: Vec<f64>,
    pub ys: Vec<f64>,
    #[value(default)]
    pub path: Vec<String>,
    /// 🖊️ The host's ephemeral press id; this session's only, never stored in the edit.
    pub press: Option<String>,
}

/// 🧱️ The leaf of one stroke under the session `config`, clipped to `clip`; the failed law as its notice code. Positions
/// are rounded to the 1/16 pixel grid here, once.
pub fn retouch_leaf(payload: &RetouchStroke, config: &RasterConfig, clip: Option<RasterSelectionSpans>) -> Result<RetouchLeaf, &'static str> {
    if config.paint_target != "pixels" {
        return Err("raster.retouch.pixels-only");
    }
    if payload.xs.len() != payload.ys.len() {
        return Err("raster.paint.points-invalid");
    }
    let whole = |value: f64| value.is_finite().then(|| value.round() as i32).ok_or("raster.paint.points-invalid");
    let points = if payload.path.is_empty() {
        payload.xs.iter().zip(&payload.ys).map(|(x, y)| Ok([whole(x * 16.0)?, whole(y * 16.0)?])).collect::<Result<Vec<_>, &'static str>>()?
    } else if payload.xs.is_empty() {
        decode_path(payload.path.iter().map(String::as_str)).map_err(|_| "raster.paint.points-invalid")?
    } else {
        return Err("raster.paint.points-invalid");
    };
    let byte = |value: f64| if value.is_finite() { (value.clamp(0.0, 1.0) * 255.0).round() as u32 } else { 255 };
    if matches!(payload.kind.as_str(), "clone" | "heal") && payload.offset_x == 0.0 && payload.offset_y == 0.0 {
        return Err("raster.paint.no-source");
    }
    let leaf = RetouchLeaf {
        layer_id: payload.layer_id.clone(),
        retouch: RasterRetouch { kind: payload.kind.clone(), offset: [whole(payload.offset_x)?, whole(payload.offset_y)?], range: payload.range.clone() },
        stroke: RasterRetouchPath { points, size: (config.brush_size * 16.0).round().clamp(16.0, 16384.0) as u32, hardness: byte(config.brush_hardness), strength: byte(config.brush_opacity) },
        selection: clip,
    };
    invariant(&leaf).map_err(|_| "raster.retouch.invalid")?;
    Ok(leaf)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

/// 🖌️ One released stroke: ONE edit holding its leaf, or a refusal that leaves zero trace.
pub fn handle(payload: &RetouchStroke, doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    paint_target_refusal(&payload.layer_id, doc.snapshot, cfg.snapshot).map_or(Ok(()), Err)?;
    let leaf = retouch_leaf(payload, cfg.snapshot, selection(cfg.snapshot, &payload.layer_id)?).map_err(raster_fault)?;
    Ok(Emit::mutations(vec![RasterMutation::RetouchStroke(leaf)]))
}
