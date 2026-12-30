//! 🗑️ Block 3D play app command — `remove-vortex-kind`.

use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "removeVortexKind")]
pub struct RemoveVortexKind {
    pub id: String,
}

pub fn handle(payload: &RemoveVortexKind, doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    if !semio_s_artifact_block_3d_model::vortex_kinds_of(doc.snapshot).iter().any(|kind| kind.id == payload.id) {
        return Ok(Emit::default());
    }
    Ok(Emit::mutations(vec![semio_s_artifact_block_3d_mut_vortex_kinds::delete_vortex_kind::delete_vortex_kind(payload.id.clone())]))
}
