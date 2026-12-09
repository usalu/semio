//! 🖱️ 🖱️ Layout play app commands command — `set-camera`.

use crate::config::LayoutConfig;
use crate::faults::WINDOW_REQUIRED;
use crate::config::LayoutConfigMutation;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_model::LayoutCamera;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️CanvasPointerDown
//#endregion 🔖️CanvasPointerDown

//#region 🔖️CanvasPointerMove
//#endregion 🔖️CanvasPointerMove

//#region 🔖️CanvasPointerUp
//#endregion 🔖️CanvasPointerUp

//#region 🔖️CanvasDragOver
//#endregion 🔖️CanvasDragOver

//#region 🔖️CanvasDragLeave
//#endregion 🔖️CanvasDragLeave

//#region 🔖️SetCamera
//#endregion 🔖️SetCamera

//#region 🔖️CanvasDrop
//#endregion 🔖️CanvasDrop

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
pub struct SetCamera {
    pub surface_id: Option<String>,
    #[dsl(block)]
    pub camera: LayoutCamera,
}

/// 🪟️ `setCamera` writes the addressed window's config in its window router; the app reducer has no window to write and refuses with [`WINDOW_REQUIRED`].
pub fn handle(_payload: &SetCamera, _doc: &ArtifactView<'_, LayoutSnapshot>, _cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    Err(WINDOW_REQUIRED.fault())
}
