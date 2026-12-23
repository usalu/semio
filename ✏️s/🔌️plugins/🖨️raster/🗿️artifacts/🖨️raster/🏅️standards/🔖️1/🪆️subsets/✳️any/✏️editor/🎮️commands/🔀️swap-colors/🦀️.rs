//! 🔀️ Exchanges the foreground and background colors.
use crate::config::{RasterConfig, RasterConfigMutation, SetBrushColorEdit, SetSecondaryColorEdit};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "swap-colors")]
pub struct SwapColors {}

pub fn handle(_: &SwapColors, _doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    Ok(Emit::config(vec![
        RasterConfigMutation::SetBrushColor(SetBrushColorEdit { value: cfg.snapshot.secondary_color.clone() }),
        RasterConfigMutation::SetSecondaryColor(SetSecondaryColorEdit { value: cfg.snapshot.brush_color.clone() }),
    ]))
}
