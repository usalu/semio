//! 🎚️ Stages one bounded parameter of the session filter without editing the document.
use crate::config::{valid_filter_options, RasterConfig, RasterConfigMutation, SetFilterOptionsEdit};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_framework_value::DslValue;
use semio_s_artifact_raster_raster_editor_controls::{parameter_of, parameter_value};

/// 🎚️ One parameter of the chosen filter's draft: `amount`, a parameter of its adjustment kind, or one entry of a list
/// parameter (`midtones.1`, `points.2.0`). An absent value drops it; an absent value without a name drops the whole draft.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "filter-parameter")]
pub struct SetFilterParameter { pub name: String, pub value: DslValue }

fn stage(payload: &SetFilterParameter, filter: &str, staged: &DslValue) -> Option<DslValue> {
    if payload.name.is_empty() { return matches!(payload.value, DslValue::Null).then(|| crate::config::initial_filter_params(filter)); }
    let mut entries = staged.as_object().map(<[_]>::to_vec).unwrap_or_default();
    let name = parameter_of(&payload.name);
    let index = entries.iter().position(|(entry, _)| entry == name);
    if matches!(payload.value, DslValue::Null) {
        if let Some(index) = index { entries.remove(index); }
        return Some(DslValue::Object(entries));
    }
    let value = parameter_value(filter, index.map(|index| &entries[index].1), &payload.name, payload.value.clone())?;
    match index {
        Some(index) => entries[index].1 = value,
        None => entries.push((name.to_string(), value)),
    }
    Some(DslValue::Object(entries))
}

pub fn handle(payload: &SetFilterParameter, _doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    let filter = &cfg.snapshot.filter_kind;
    let Some(params) = stage(payload, filter, cfg.snapshot.filter_params()).filter(|params| valid_filter_options(filter, params)) else {
        return Err(crate::commands::paint_refusal::raster_fault("raster.filter.invalid"));
    };
    if &params == cfg.snapshot.filter_params() { return Ok(Emit::default()); }
    Ok(Emit::config(vec![RasterConfigMutation::SetFilterOptions(SetFilterOptionsEdit { filter: filter.clone(), params })]))
}
