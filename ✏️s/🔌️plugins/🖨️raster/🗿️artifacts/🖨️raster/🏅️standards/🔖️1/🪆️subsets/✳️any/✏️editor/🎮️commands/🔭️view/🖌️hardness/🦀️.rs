//! 🖌️ One keyboard step of brush hardness up or down.

use crate::config::{RasterConfig, RasterConfigMutation, SetBrushHardnessEdit};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🪜️ The next hardness one tenth up or down on the tenth grid, inside 0..=1.
pub fn stepped_hardness(hardness: f64, harder: bool) -> f64 {
    let tenths = hardness * 10.0;
    let next = if harder { (tenths + 1e-9).floor() + 1.0 } else { (tenths - 1e-9).ceil() - 1.0 };
    next.clamp(0.0, 10.0) / 10.0
}

fn step(config: &RasterConfig, harder: bool) -> Emit<RasterMutation, RasterConfigMutation> {
    let value = stepped_hardness(config.brush_hardness, harder);
    if value == config.brush_hardness { return Emit::default(); }
    Emit::config(vec![RasterConfigMutation::SetBrushHardness(SetBrushHardnessEdit { value })])
}

pub mod increase_brush_hardness {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "increase-brush-hardness")]
    pub struct IncreaseBrushHardness {}

    pub fn handle(_: &IncreaseBrushHardness, _doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
        Ok(step(cfg.snapshot, true))
    }
}

pub mod decrease_brush_hardness {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "decrease-brush-hardness")]
    pub struct DecreaseBrushHardness {}

    pub fn handle(_: &DecreaseBrushHardness, _doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
        Ok(step(cfg.snapshot, false))
    }
}
