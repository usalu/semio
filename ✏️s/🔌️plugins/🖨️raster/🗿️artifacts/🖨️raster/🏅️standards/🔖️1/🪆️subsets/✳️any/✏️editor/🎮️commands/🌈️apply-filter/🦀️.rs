//! 🌈️ Raster play app commands — `apply-filter`: one image filter from the editing menu. A host names the layer, the filter
//! and its parameters; the command builds ONE parametric `apply-filter` leaf on the layer's pixels with the session pixel
//! selection (a flip mirrors the whole image) — one edit, one history row whose filter and parameters time travel edits. A
//! filter changes colour channels, so a session painting the mask is refused. The image is
//! filtered by the leaf on its base, never by the host (design §17.2, ticket 26/09/30/NON-DESTRUCTIVE-HISTORY-EDITING).

use super::paint_stroke::{paint_target_refusal, selection};
use crate::config::{RasterConfig, RasterConfigMutation};
use semio_s_artifact_raster_raster_mutations_pixels::apply_filter::{invariant, ApplyFilter as ApplyFilterLeaf};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_framework_value::DslValue;

/// 🌈️ One menu filter as both hosts dispatch it: the layer, the filter and its parameters (empty for a filter without any).
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "apply-filter")]
pub struct ApplyFilter {
    pub layer_id: String,
    pub filter: String,
    pub params: DslValue,
    pub press: Option<String>,
}

/// 🎛️ Resolves an Inspector filter against its admitted configuration without reallocating its owned string.
pub fn resolve_configured_filter(payload: &mut ApplyFilter, config: &RasterConfig) -> Result<(), &'static str> {
    if payload.filter == "currentFilterConfiguration" {
        if config.filter_kind.len() > payload.filter.capacity() { return Err("raster.filter.invalid"); }
        payload.filter.clear();
        payload.filter.push_str(&config.filter_kind);
        payload.params = config.filter_params().clone();
    }
    Ok(())
}

/// 🎲️ Noise without a stated seed gets one chosen once from `entropy`, so the stored edit always replays the same grain.
pub fn with_noise_seed(filter: &str, params: DslValue, entropy: &str) -> DslValue {
    let DslValue::Object(mut entries) = params else { return params };
    if filter == "noise" && entries.iter().all(|(name, _)| name != "seed") {
        let seed = entropy.bytes().fold(0x811c_9dc5_u32, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193));
        entries.push(("seed".to_string(), DslValue::uint(u64::from(seed))));
    }
    DslValue::Object(entries)
}

/// 🫥️ Whether the leaf's amount is the one that leaves every pixel as it is.
pub fn changes_nothing(leaf: &ApplyFilterLeaf) -> bool {
    let neutral = match leaf.filter.as_str() {
        "brightness" | "contrast" | "saturation" | "sharpen" | "blur" | "gaussianBlur" => 0.0,
        "gamma" => 1.0,
        _ => return false,
    };
    semio_s_artifact_raster_raster_mutations_pixels::apply_filter::amount(leaf) == Some(neutral)
}

/// 🧱️ The one leaf a menu filter means on `document` under the session `config`, refused (zero trace) when the session
/// paints the mask, when the layer cannot take it — no such layer, a hidden or locked one, a layer without pixels — or when
/// the filter or its parameters are not ones the leaf admits.
pub fn apply_filter_leaf(payload: &ApplyFilter, document: &RasterSnapshot, config: &RasterConfig) -> Result<RasterMutation, Fault> {
    if config.paint_target != "pixels" {
        return Err(Fault::new(FaultOrigin::App, FaultCode::new("raster.filter.pixels-only"), "A filter changes the colours of a layer's pixels; switch the edit target to pixels."));
    }
    paint_target_refusal(&payload.layer_id, document, config).map_or(Ok(()), Err)?;
    if semio_s_artifact_raster_raster_mutations_pixels::apply_filter::moves_alpha(&payload.filter) && matches!(semio_s_artifact_raster_raster_model::find_layer(&document.layers, &payload.layer_id), Some(semio_s_artifact_raster_raster_model::RasterLayerNode::Pixel { alpha_locked: true, .. })) {
        return Err(Fault::from("raster.paint.alpha-locked"));
    }
    let mut resolved = payload.clone();
    resolve_configured_filter(&mut resolved, config).map_err(|message| Fault::new(FaultOrigin::App, FaultCode::new("raster.filter.invalid"), message))?;
    let whole = matches!(resolved.filter.as_str(), "flipHorizontal" | "flipVertical");
    let selected = if whole { None } else { selection(config, &resolved.layer_id)? };
    let entropy = semio_s_artifact_raster_raster_model::find_layer(&document.layers, &resolved.layer_id).and_then(|layer| match layer { semio_s_artifact_raster_raster_model::RasterLayerNode::Pixel { image_key, .. } => image_key.clone(), _ => None }).unwrap_or_else(|| resolved.layer_id.clone());
    let params = with_noise_seed(&resolved.filter, resolved.params, &entropy);
    let leaf = ApplyFilterLeaf { layer_id: resolved.layer_id, filter: resolved.filter, params, selection: selected };
    invariant(&leaf).map_err(|(field, message)| Fault::new(FaultOrigin::App, FaultCode::new("raster.filter.invalid"), format!("{field}: {message}")))?;
    if changes_nothing(&leaf) { return Err(Fault::from("raster.filter.unchanged")); }
    Ok(RasterMutation::ApplyFilter(leaf))
}

/// 🌈️ One menu filter: ONE edit holding its leaf, or a refusal that leaves zero trace.
pub fn handle(payload: &ApplyFilter, doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    Ok(Emit::mutations(vec![apply_filter_leaf(payload, doc.snapshot, cfg.snapshot)?]))
}
