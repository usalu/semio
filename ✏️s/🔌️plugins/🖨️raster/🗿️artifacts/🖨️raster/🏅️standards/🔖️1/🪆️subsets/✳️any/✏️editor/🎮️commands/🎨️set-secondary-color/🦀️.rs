//! 🎨️ Sets the session background color.
use crate::config::{recorded_colors, RasterConfig, RasterConfigMutation, SetSecondaryColorEdit};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "secondary-color")]
pub struct SetSecondaryColor {
    pub value: String,
}

pub fn handle(payload: &SetSecondaryColor, _doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    if !crate::config::valid_brush_color(&payload.value) { return Err(Fault::from("raster.brush.color-invalid")); }
    let mut mutations = recorded_colors(cfg.snapshot, &[&payload.value]);
    mutations.push(RasterConfigMutation::SetSecondaryColor(SetSecondaryColorEdit { value: payload.value.clone() }));
    Ok(Emit::config(mutations))
}
