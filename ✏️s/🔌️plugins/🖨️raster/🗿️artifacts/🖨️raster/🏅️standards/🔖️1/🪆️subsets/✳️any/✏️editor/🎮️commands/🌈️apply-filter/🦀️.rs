//! 🌈️ Raster play app commands — `apply-filter`: one image filter from the editing menu. A host names the layer, the filter
//! and its amount; the command builds ONE parametric `apply-filter` leaf on the layer's pixels with the session pixel
//! selection (a flip mirrors the whole image) — one edit, one history row whose filter and amount time travel edits. A
//! filter changes colour channels, so a session painting the mask is refused. The image is
//! filtered by the leaf on its base, never by the host (design §17.2, ticket 26/09/30/NON-DESTRUCTIVE-HISTORY-EDITING).

use super::paint_stroke::{paint_target_refusal, selection};
use crate::config::{RasterConfig, RasterConfigMutation};
use semio_s_artifact_raster_raster_mutations_pixels::apply_filter::{invariant, ApplyFilter as ApplyFilterLeaf};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🌈️ One menu filter as both hosts dispatch it: the layer, the filter and its amount (0 for a filter without one).
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "apply-filter")]
pub struct ApplyFilter {
    pub layer_id: String,
    pub filter: String,
    pub amount: f64,
}

/// 🎛️ Resolves an Inspector filter against its admitted configuration without reallocating its owned string.
pub fn resolve_configured_filter(payload: &mut ApplyFilter, config: &RasterConfig) -> Result<(), &'static str> {
    if payload.filter == "currentFilterConfiguration" {
        if config.filter_kind.len() > payload.filter.capacity() { return Err("raster.filter.invalid"); }
        payload.filter.clear();
        payload.filter.push_str(&config.filter_kind);
        payload.amount = config.filter_amount;
    }
    Ok(())
}

/// 🧱️ The one leaf a menu filter means on `document` under the session `config`, refused (zero trace) when the session
/// paints the mask, when the layer cannot take it — no such layer, a hidden or locked one, a layer without pixels — or when
/// the filter or its amount is not one the leaf admits.
pub fn apply_filter_leaf(payload: &ApplyFilter, document: &RasterSnapshot, config: &RasterConfig) -> Result<RasterMutation, Fault> {
    if config.paint_target != "pixels" {
        return Err(Fault::new(FaultOrigin::App, FaultCode::new("raster.filter.pixels-only"), "A filter changes the colours of a layer's pixels; switch the edit target to pixels."));
    }
    paint_target_refusal(&payload.layer_id, document, config).map_or(Ok(()), Err)?;
    let mut resolved = payload.clone();
    resolve_configured_filter(&mut resolved, config).map_err(|message| Fault::new(FaultOrigin::App, FaultCode::new("raster.filter.invalid"), message))?;
    let whole = matches!(resolved.filter.as_str(), "flipHorizontal" | "flipVertical");
    let selected = if whole { None } else { selection(config, &resolved.layer_id)? };
    let leaf = ApplyFilterLeaf { layer_id: resolved.layer_id, filter: resolved.filter, amount: resolved.amount, selection: selected };
    invariant(&leaf).map_err(|(field, message)| Fault::new(FaultOrigin::App, FaultCode::new("raster.filter.invalid"), format!("{field}: {message}")))?;
    Ok(RasterMutation::ApplyFilter(leaf))
}

/// 🌈️ One menu filter: ONE edit holding its leaf, or a refusal that leaves zero trace.
pub fn handle(payload: &ApplyFilter, doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    Ok(Emit::mutations(vec![apply_filter_leaf(payload, doc.snapshot, cfg.snapshot)?]))
}
