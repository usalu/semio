//! 🎚️ Stages one bounded parameter of the session filter without editing the document.
use crate::config::{valid_filter_options, RasterConfig, RasterConfigMutation, SetFilterOptionsEdit};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_framework_value::DslValue;
use semio_s_artifact_raster_raster_editor_controls::{parameter_of, parameter_value};

/// 🎚️ One parameter of the chosen filter's draft: `amount`, a parameter of its adjustment kind, or one entry of a list
/// parameter (`midtones.1`, `points.2.0`). An amount beyond the filter's range is
/// staged as the nearest limit, so the field shows what Apply will use. An absent value drops it; an absent value without a name drops the whole draft.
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
    let mut value = parameter_value(filter, index.map(|index| &entries[index].1), &payload.name, payload.value.clone())?;
    if let (true, Some(Some((minimum, maximum))), Some(typed)) = (name == "amount", crate::config::filter_range(filter), value.as_f64()) {
        if typed < minimum || typed > maximum { value = DslValue::float(typed.clamp(minimum, maximum)); }
    }
    match index {
        Some(index) => entries[index].1 = value,
        None => entries.push((name.to_string(), value)),
    }
    Some(DslValue::Object(entries))
}

/// 📣️ What to tell the person whose typed amount lay beyond the filter's range, in their language.
pub fn limit_notice(payload: &SetFilterParameter, filter: &str, locale: &str) -> Option<String> {
    if parameter_of(&payload.name) != "amount" { return None; }
    let typed = parameter_value(filter, None, &payload.name, payload.value.clone())?.as_f64()?;
    let (minimum, maximum) = crate::config::filter_range(filter)??;
    if !(typed < minimum || typed > maximum) { return None; }
    let limit = typed.clamp(minimum, maximum);
    Some(if locale.starts_with("de") { format!("Die Stärke liegt zwischen {minimum} und {maximum}. Sie wurde auf {limit} gesetzt.") } else { format!("The amount lies between {minimum} and {maximum}. It was set to {limit}.") })
}

/// 🗣️ [`handle`], telling the person when their amount was set to a limit.
pub fn handle_localized(payload: &SetFilterParameter, doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>, locale: &str) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    let mut emit = handle(payload, doc, cfg)?;
    emit.effects.extend(limit_notice(payload, &cfg.snapshot.filter_kind, locale).map(|message| semio_plugin::Effect::Notify { message }));
    Ok(emit)
}

pub fn handle(payload: &SetFilterParameter, _doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    let filter = &cfg.snapshot.filter_kind;
    let Some(params) = stage(payload, filter, cfg.snapshot.filter_params()).filter(|params| valid_filter_options(filter, params)) else {
        return Err(crate::commands::paint_refusal::raster_fault("raster.filter.invalid"));
    };
    if &params == cfg.snapshot.filter_params() { return Ok(Emit::default()); }
    Ok(Emit::config(vec![RasterConfigMutation::SetFilterOptions(SetFilterOptionsEdit { filter: filter.clone(), params })]))
}
