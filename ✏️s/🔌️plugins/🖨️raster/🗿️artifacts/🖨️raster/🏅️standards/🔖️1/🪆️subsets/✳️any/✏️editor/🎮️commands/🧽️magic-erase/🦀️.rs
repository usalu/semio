//! 🧽️ `magicErase` — one click of the magic eraser makes every pixel similar to the clicked one transparent, as one
//! `erase-similar` edit: the session's colour tolerance and contiguity, clipped to the pixel selection.

use super::paint_refusal::{paint_target_refusal, raster_fault, selection};
use crate::config::{RasterConfig, RasterConfigMutation};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_model::{find_layer, RasterLayerNode};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_raster_raster_mutations_pixels::erase_similar::EraseSimilar;
use semio_s_artifact_raster_raster_mutations_pixels::fill_region::RasterSeed;

/// 🧽️ One magic eraser click as both hosts dispatch it: the layer and the clicked point in its image's pixels.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "magic-erase")]
pub struct MagicErase {
    pub layer_id: String,
    pub x: f64,
    pub y: f64,
    /// 🖊️ The host's ephemeral press id; this session's only, never stored in the edit.
    pub press: Option<String>,
}

/// 🧱️ The one leaf a click means on `document` under the session `config`, refused (zero trace) when the layer cannot take it.
pub fn magic_erase_leaf(payload: &MagicErase, document: &RasterSnapshot, config: &RasterConfig) -> Result<EraseSimilar, Fault> {
    if !(payload.x.is_finite() && payload.y.is_finite() && payload.x >= 0.0 && payload.y >= 0.0 && config.fill_tolerance <= 255) {
        return Err(raster_fault("raster.fill.seed-invalid"));
    }
    paint_target_refusal(&payload.layer_id, document, config).map_or(Ok(()), Err)?;
    if config.paint_target == "pixels" && matches!(find_layer(&document.layers, &payload.layer_id), Some(RasterLayerNode::Pixel { alpha_locked: true, .. })) {
        return Err(raster_fault("raster.paint.alpha-locked"));
    }
    let seed = RasterSeed { x: payload.x.floor() as u32, y: payload.y.floor() as u32 };
    Ok(EraseSimilar { layer_id: payload.layer_id.clone(), target: config.paint_target.clone(), seed, tolerance: config.fill_tolerance, contiguous: config.paint_tools.magic_contiguous, selection: selection(config, &payload.layer_id)? })
}

/// 🧽️ One click: ONE edit holding its leaf.
pub fn handle(payload: &MagicErase, doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    let leaf = magic_erase_leaf(payload, doc.snapshot, cfg.snapshot)?;
    Ok(Emit::mutations(vec![RasterMutation::EraseSimilar(leaf)]))
}
