//! 🌈️ `paintGradient` — one drag from a start to an end pixel paints the session's foreground-to-background gradient over the
//! layer's paint target as one `gradient-fill` edit, clipped to the pixel selection.

use super::paint_refusal::{paint_target_refusal, raster_fault, selection};
use crate::config::{resolved_gradient_stops, RasterConfig, RasterConfigMutation};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::RasterSelectionSpans;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_raster_raster_mutations_pixels::gradient_fill::{invariant, GradientFill, RasterGradient, RasterGradientStop};

/// 🌈️ One finished gradient drag: the layer, `linear` or `radial`, the end points in layer pixels and dithering.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "paint-gradient")]
#[value(rename_all = "camelCase")]
pub struct PaintGradient {
    pub layer_id: String,
    pub shape: String,
    pub start_x: f64,
    pub start_y: f64,
    pub end_x: f64,
    pub end_y: f64,
    pub dither: bool,
    /// 🖊️ The host's ephemeral press id; this session's only, never stored in the edit.
    pub press: Option<String>,
}

/// 🧱️ The leaf of one drag under the session `config`, clipped to `clip`; the failed law as its notice code.
pub fn gradient_leaf(payload: &PaintGradient, config: &RasterConfig, clip: Option<RasterSelectionSpans>) -> Result<GradientFill, &'static str> {
    let pixel = |value: f64| value.is_finite().then(|| value.round() as i32).ok_or("raster.gradient.invalid");
    let opacity = if config.brush_opacity.is_finite() { (config.brush_opacity.clamp(0.0, 1.0) * 255.0).round() as u32 } else { 255 };
    let leaf = GradientFill {
        layer_id: payload.layer_id.clone(),
        target: config.paint_target.clone(),
        gradient: RasterGradient {
            shape: payload.shape.clone(),
            start: [pixel(payload.start_x)?, pixel(payload.start_y)?],
            end: [pixel(payload.end_x)?, pixel(payload.end_y)?],
            stops: resolved_gradient_stops(config).into_iter().map(|(at, color)| RasterGradientStop { at, color: color.iter().map(|channel| u32::from(*channel)).collect() }).collect(),
            dither: payload.dither,
            opacity,
        },
        selection: clip,
    };
    invariant(&leaf).map_err(|_| "raster.gradient.invalid")?;
    Ok(leaf)
}

/// 🌈️ One gradient drag: ONE edit holding its leaf, or a refusal that leaves zero trace.
pub fn handle(payload: &PaintGradient, doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    paint_target_refusal(&payload.layer_id, doc.snapshot, cfg.snapshot).map_or(Ok(()), Err)?;
    let leaf = gradient_leaf(payload, cfg.snapshot, selection(cfg.snapshot, &payload.layer_id)?).map_err(raster_fault)?;
    Ok(Emit::mutations(vec![RasterMutation::GradientFill(leaf)]))
}
