//! 🎯️ `focus-selection` command: the camera frames the selected connection points, keeping its viewing direction; with none selected it returns to the block's own pose.

use crate::selection::{focus_camera, viewing_camera};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_mutations::Block3dMutation;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "focusSelection")]
pub struct FocusSelection {
    #[value(default)]
    pub ids: Vec<String>,
}

pub fn handle(payload: &FocusSelection, doc: &ArtifactView<'_, Block3dSnapshot>, cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    let current = viewing_camera(doc.snapshot, cfg.snapshot.camera.as_ref());
    let camera = focus_camera(doc.snapshot, &payload.ids, &current).unwrap_or_else(|| viewing_camera(doc.snapshot, None));
    Ok(Emit::config(vec![Block3dConfigMutation::SetCamera { camera }]))
}
