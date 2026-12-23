//! 🖌️ Shrinks the brush one step; steps widen with the size.
use crate::config::{RasterConfig, RasterConfigMutation, SetBrushSizeEdit};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "decrease-brush-size")]
pub struct DecreaseBrushSize {}

pub fn handle(_: &DecreaseBrushSize, _doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    let value = crate::stepped_brush_size(cfg.snapshot.brush_size, false);
    Ok(Emit::config(vec![RasterConfigMutation::SetBrushSize(SetBrushSizeEdit { value })]))
}
