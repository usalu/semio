//! 📄️ Reads a picked `.cube` text into the filter draft, or sets it on lookup table adjustment layers as one `patchLayers`.
use super::{ArtifactView, ConfigView, DslValue, Effect, Emit, Fault, RasterConfig, RasterConfigMutation, RasterMutation, RasterSnapshot, RequestId};
use crate::commands::paint_refusal::raster_fault;
use crate::config::{valid_filter_options, SetFilterOptionsEdit};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "import-cube-file")]
pub struct ImportCubeFile {
    pub layer_ids: Vec<String>,
    pub payload: String,
}

pub fn handle(payload: &ImportCubeFile, _: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    let cube = DslValue::String(payload.payload.clone());
    if payload.payload.is_empty() || semio_s_artifact_raster_raster_model::effect_from_lookup("lut", &|name| (name == "cube").then_some(&cube)).is_err() {
        return Err(raster_fault("raster.import.cube"));
    }
    if !payload.layer_ids.is_empty() {
        let layers = DslValue::Array(payload.layer_ids.iter().cloned().map(DslValue::String).collect());
        let args = DslValue::Object(vec![("layerIds".into(), layers), ("field".into(), DslValue::String("cube".into())), ("value".into(), cube)]);
        return Ok(Emit::effect(Effect::DispatchAction { req: RequestId(0), action: "patchLayers".into(), args: Some(args), delay_ms: 0 }));
    }
    let mut entries = vec![("cube".to_string(), cube)];
    if cfg.snapshot.filter_kind == "lut" {
        entries.extend(cfg.snapshot.filter_params().get("amount").map(|amount| ("amount".to_string(), amount.clone())));
    }
    let params = DslValue::Object(entries);
    if !valid_filter_options("lut", &params) {
        return Err(raster_fault("raster.import.cube"));
    }
    Ok(Emit::config(vec![RasterConfigMutation::SetFilterOptions(SetFilterOptionsEdit { filter: "lut".into(), params })]))
}
