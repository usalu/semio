//! 🧭️ `standard-view` command: the camera looks at its target from a fixed direction, keeping its distance.

use crate::refusal::{refusal, VALUE_INVALID};
use crate::selection::{standard_camera, viewing_camera};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_mutations::Block3dMutation;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "standardView")]
pub struct StandardView {
    pub view: String,
}

pub fn handle(payload: &StandardView, doc: &ArtifactView<'_, Block3dSnapshot>, cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    let current = viewing_camera(doc.snapshot, cfg.snapshot.camera.as_ref());
    let camera = standard_camera(&current, &payload.view).ok_or_else(|| refusal(VALUE_INVALID))?;
    Ok(Emit::config(vec![Block3dConfigMutation::SetCamera { camera }]))
}
