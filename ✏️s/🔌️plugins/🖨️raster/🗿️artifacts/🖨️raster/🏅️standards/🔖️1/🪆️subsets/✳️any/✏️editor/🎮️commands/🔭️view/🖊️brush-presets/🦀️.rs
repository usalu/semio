//! 🖊️ One keyboard step to the next or previous brush preset.

use crate::config::{all_brush_presets, brush_preset_edits, current_brush, stepped_brush_preset, RasterConfig, RasterConfigMutation};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

fn step(config: &RasterConfig, forward: bool) -> Emit<RasterMutation, RasterConfigMutation> {
    let presets = all_brush_presets(&config.paint_tools.brush_presets);
    stepped_brush_preset(&presets, &current_brush(config, ""), forward).map_or_else(Emit::default, |preset| Emit::config(brush_preset_edits(preset, config)))
}

pub mod next_brush_preset {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "next-brush-preset")]
    pub struct NextBrushPreset {}

    pub fn handle(_: &NextBrushPreset, _doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
        Ok(step(cfg.snapshot, true))
    }
}

pub mod previous_brush_preset {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "previous-brush-preset")]
    pub struct PreviousBrushPreset {}

    pub fn handle(_: &PreviousBrushPreset, _doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
        Ok(step(cfg.snapshot, false))
    }
}
