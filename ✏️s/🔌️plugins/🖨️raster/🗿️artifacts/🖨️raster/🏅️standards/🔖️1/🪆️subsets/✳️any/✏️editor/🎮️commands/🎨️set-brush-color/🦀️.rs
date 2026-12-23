//! 🖌️ 🖌️ Raster play app commands command — `set-brush-color`.

use crate::config::{recorded_colors, RasterConfig, RasterConfigMutation, SetBrushColorEdit};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "brush-color")]
pub struct SetBrushColor {
    pub value: String,
}

pub fn handle(payload: &SetBrushColor, _doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    if !crate::config::valid_brush_color(&payload.value) { return Err(crate::raster_fault("raster.brush.color-invalid")); }
    let mut mutations = recorded_colors(cfg.snapshot, &[&payload.value]);
    mutations.push(RasterConfigMutation::SetBrushColor(SetBrushColorEdit { value: payload.value.clone() }));
    Ok(Emit::config(mutations))
}
