//! 🔷️ Choose which shape the shape tool draws.
use crate::config::{RasterConfig, RasterConfigMutation, RasterPaintTools};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_mutations::RasterMutation;

/// 🔷️ The `set-shape-kind` payload.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "shape-kind")]
pub struct SetShapeKind {
    pub value: String,
}

/// 🔷️ Stores the shape kind in the session config.
pub fn handle(payload: &SetShapeKind, _doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    let tools = RasterPaintTools { shape_kind: payload.value.clone(), ..cfg.snapshot.paint_tools.clone() };
    if !tools.valid() {
        return Err(crate::commands::paint_refusal::raster_fault("raster.content.shape-unknown"));
    }
    Ok(if tools == cfg.snapshot.paint_tools { Emit::default() } else { Emit::config(vec![RasterConfigMutation::SetPaintTools(tools)]) })
}
