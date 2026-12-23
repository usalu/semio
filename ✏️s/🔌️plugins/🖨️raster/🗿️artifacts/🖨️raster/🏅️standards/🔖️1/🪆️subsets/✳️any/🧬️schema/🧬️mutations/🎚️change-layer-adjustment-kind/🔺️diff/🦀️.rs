//! 🔺️ `change-layer-adjustment-kind` sparse diff — writes `adjustment_kind` and one row per parameter of either kind;
//! refused when the addressed layer is no `Adjustment`, the kind is unknown or the parameters make no effect.

use semio_s_artifact_raster_raster_diff::{diff_patch_layer, RasterDiff};
use semio_s_artifact_raster_raster_model::find_layer;
use semio_s_artifact_raster_raster_model::{adjustment_parameter_default, adjustment_parameter_names, validate_adjustment, RasterAdjustmentParameter, RasterAdjustmentValue, RasterLayerNode, RasterLayerPatch, RasterOwnedMap, RASTER_ADJUSTMENT_KINDS};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_framework_value::DslValue;

use crate::change_layer_adjustment_kind::mutation::ChangeLayerAdjustmentKind;

//#region 🔖️Reset
/// 📇️ Every parameter name of either kind, in an order independent of the direction of the change.
pub fn reset_names(from: &str, to: &str) -> Vec<&'static str> {
    let mut names: Vec<&'static str> = adjustment_parameter_names(from).iter().chain(adjustment_parameter_names(to)).copied().collect();
    names.sort_unstable();
    names.dedup();
    names
}

/// 🎯️ The value a parameter has after the change: the override, else the new kind's default; `None` is absent.
pub fn reset_value(payload: &ChangeLayerAdjustmentKind, name: &str) -> Option<DslValue> {
    match payload.params.as_ref().and_then(|params| params.value().get(name)) {
        Some(DslValue::Null) => None,
        Some(value) => Some(value.clone()),
        None => adjustment_parameter_default(&payload.new_adjustment_kind, name),
    }
}

/// ✅️ Checks the change against the layer's kind, without reading its current parameter values of either kind.
pub fn validate_target(payload: &ChangeLayerAdjustmentKind, layer: &RasterLayerNode) -> Result<(), protocol::OutcomeCode> {
    let RasterLayerNode::Adjustment { adjustment_kind, .. } = layer else { return Err(protocol::OutcomeCode::TargetMissing) };
    let kind = payload.new_adjustment_kind.as_str();
    if !RASTER_ADJUSTMENT_KINDS.contains(&kind) {
        return Err(protocol::OutcomeCode::Invariant);
    }
    let names = reset_names(adjustment_kind, kind);
    match payload.params.as_ref().map(RasterAdjustmentValue::value) {
        None => {}
        Some(DslValue::Object(entries)) if entries.iter().all(|(name, _)| names.contains(&name.as_str())) => {}
        Some(_) => return Err(protocol::OutcomeCode::Invariant),
    }
    let values: Vec<(&str, Option<DslValue>)> = names.iter().map(|name| (*name, reset_value(payload, name))).collect();
    validate_adjustment(kind, &|name| values.iter().find(|(key, _)| *key == name).and_then(|(_, value)| value.as_ref())).map_err(|_| protocol::OutcomeCode::Invariant)
}

/// 👣️ The next parameter a resumable apply still has to write, while the layer still has its old kind.
pub fn next_reset(payload: &ChangeLayerAdjustmentKind, kind: &str, params: &RasterOwnedMap<DslValue>) -> Option<(&'static str, Option<DslValue>)> {
    reset_names(kind, &payload.new_adjustment_kind).into_iter().find_map(|name| {
        let value = reset_value(payload, name);
        (params.get(name) != value.as_ref()).then_some((name, value))
    })
}

/// 📏️ The heap bytes a parameter value owns.
pub fn value_bytes(value: &DslValue) -> usize {
    match value {
        DslValue::String(text) => text.len(),
        DslValue::Bytes(bytes) => bytes.len(),
        DslValue::Array(items) => items.iter().map(|item| size_of::<DslValue>() + value_bytes(item)).sum(),
        DslValue::Object(entries) => entries.iter().map(|(key, item)| size_of::<(String, DslValue)>() + key.len() + value_bytes(item)).sum(),
        DslValue::Null | DslValue::Bool(_) | DslValue::Number(_) => 0,
    }
}
//#endregion 🔖️Reset

//#region 🔖️Diff
pub fn diff(payload: &ChangeLayerAdjustmentKind, base: &RasterSnapshot) -> protocol::MutationOutcome<RasterDiff> {
    let Some(layer) = find_layer(&base.layers, &payload.layer_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Layer \"{}\" does not exist.", payload.layer_id), [payload.layer_id.clone()]);
    };
    let RasterLayerNode::Adjustment { adjustment_kind, .. } = layer else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Layer \"{}\" is not an adjustment layer.", payload.layer_id), [payload.layer_id.clone()]);
    };
    if *adjustment_kind == payload.new_adjustment_kind && payload.params.is_none() {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Layer \"{}\" adjustment kind is already \"{}\".", payload.layer_id, payload.new_adjustment_kind));
    }
    if let Err(code) = validate_target(payload, layer) {
        return protocol::MutationOutcome::refuse(code, "Adjustment kind cannot be applied to this layer.", [payload.layer_id.clone()]);
    }
    let rows = reset_names(adjustment_kind, &payload.new_adjustment_kind).into_iter().map(|name| RasterAdjustmentParameter { parameter: name.into(), value: reset_value(payload, name).map(RasterAdjustmentValue::new) }).collect();
    protocol::MutationOutcome::new(diff_patch_layer(&payload.layer_id, RasterLayerPatch { adjustment_kind: Some(payload.new_adjustment_kind.clone()), adjustment_parameters: Some(rows), ..Default::default() }))
}
//#endregion 🔖️Diff
