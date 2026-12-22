//! 🪄️ Sets the session radius grow, shrink and feather apply to the pixel selection (1..256).
use crate::config::{valid_selection_radius, RasterConfig, RasterConfigMutation, SetSelectionRadiusEdit};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "selection-radius")]
pub struct SetSelectionRadius {
    pub value: u32,
}

pub fn handle(payload: &SetSelectionRadius, _doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    if !valid_selection_radius(payload.value) {
        return Err(crate::commands::paint_stroke::raster_fault("raster.selection.radius-invalid"));
    }
    Ok(Emit::config(vec![RasterConfigMutation::SetSelectionRadius(SetSelectionRadiusEdit { value: payload.value })]))
}
