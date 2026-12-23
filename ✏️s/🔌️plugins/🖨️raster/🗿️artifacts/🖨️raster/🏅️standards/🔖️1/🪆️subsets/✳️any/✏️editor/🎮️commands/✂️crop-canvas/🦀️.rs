//! ✂️ Commit of the crop tool: the canvas becomes the cropped rectangle of document space. Pixels stay where they are.
use crate::{fault, RasterConfig, RasterConfigMutation, RasterMutation, RasterSnapshot};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_raster_raster_model::RasterCanvas;
use semio_s_artifact_raster_raster_mutations_layer_props::change_canvas::ChangeCanvas;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "crop-canvas")]
pub struct CropCanvas {
    pub x: f64,
    pub y: f64,
    pub width: u32,
    pub height: u32,
}

/// ✂️ The cropped canvas as a change of `expected`; `None` when the rectangle stays.
pub fn change(payload: &CropCanvas, expected: RasterCanvas) -> Result<Option<ChangeCanvas>, &'static str> {
    let canvas = RasterCanvas { x: payload.x, y: payload.y, width: payload.width, height: payload.height };
    canvas.validate().map_err(|_| "raster.transform.invalid")?;
    Ok((canvas != expected).then(|| ChangeCanvas { expected, canvas }))
}

pub fn handle(payload: &CropCanvas, doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    Ok(Emit::mutations(change(payload, doc.snapshot.canvas).map_err(fault)?.map(RasterMutation::ChangeCanvas).into_iter().collect()))
}
