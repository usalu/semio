//! ➖️ Block 3D play app command — `remove-vortex`.

use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "removeVortex")]
pub struct RemoveVortex {
    pub id: String,
}

pub fn handle(payload: &RemoveVortex, doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    if !doc.snapshot.vortices.iter().any(|vortex| vortex.id == payload.id) {
        return Ok(Emit::default());
    }
    Ok(Emit::mutations(vec![semio_s_artifact_block_3d_mut_vortices::delete_vortex::delete_vortex(payload.id.clone())]))
}
