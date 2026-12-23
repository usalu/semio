//! 🌈️ Chooses a session filter and its valid initial parameters without editing the document.
use crate::config::{RasterConfig, RasterConfigMutation, SetFilterOptionsEdit};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "filter-kind")]
pub struct SetFilterKind { pub value: String }

pub fn handle(payload: &SetFilterKind, _doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    if crate::config::filter_range(&payload.value).is_none() { return Err(crate::commands::paint_refusal::raster_fault("raster.filter.invalid")); }
    let params = if cfg.snapshot.filter_kind == payload.value { cfg.snapshot.filter_params().clone() } else { crate::config::initial_filter_params(&payload.value) };
    Ok(Emit::config(vec![RasterConfigMutation::SetFilterOptions(SetFilterOptionsEdit { filter: payload.value.clone(), params })]))
}
