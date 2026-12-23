//! ♻️ Restores the default foreground and background colours.

use crate::config::{recorded_colors, RasterConfig, RasterConfigMutation, SetBrushColorEdit, SetSecondaryColorEdit};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "reset-colors")]
pub struct ResetColors {}

pub fn handle(_: &ResetColors, _doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    let defaults = RasterConfig::default();
    let mut mutations = recorded_colors(cfg.snapshot, &[&defaults.brush_color]);
    mutations.push(RasterConfigMutation::SetBrushColor(SetBrushColorEdit { value: defaults.brush_color }));
    mutations.push(RasterConfigMutation::SetSecondaryColor(SetSecondaryColorEdit { value: defaults.secondary_color }));
    Ok(Emit::config(mutations))
}
