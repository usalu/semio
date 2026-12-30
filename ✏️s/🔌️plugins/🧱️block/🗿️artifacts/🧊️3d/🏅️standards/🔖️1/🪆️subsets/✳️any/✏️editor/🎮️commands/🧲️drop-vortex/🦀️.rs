//! 🧲️ `drop-vortex` command: a connection point dragged onto a surface takes the hit point and faces along its normal, as one edit.

use crate::selection::drop_mutations;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_block_3d_editor_config::{block3d_window_view, Block3dConfig, Block3dConfigMutation};
use semio_s_artifact_block_3d_editor_modes::world::instance_offset_for_representation;
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_mutations::Block3dMutation;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "dropVortex")]
pub struct DropVortex {
    #[value(default)]
    pub window_id: String,
    pub id: String,
    #[value(default)]
    pub object_id: String,
    pub position: [f64; 3],
    pub normal: [f64; 3],
}

pub fn handle(payload: &DropVortex, doc: &ArtifactView<'_, Block3dSnapshot>, cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    let view = block3d_window_view(cfg.snapshot, &payload.window_id);
    let offset = instance_offset_for_representation(doc.snapshot, &view, &payload.object_id);
    let position = [0, 1, 2].map(|axis| payload.position[axis] - offset[axis]);
    Ok(Emit::mutations(drop_mutations(doc.snapshot, &payload.id, position, payload.normal)))
}
