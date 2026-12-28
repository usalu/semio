//! 🗂️ Declares the retained file-picker command for original Semio BRep files.

use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_mutations::Block3dMutation;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "openImportBrep")]
pub struct OpenImportBrep {}

pub fn handle(
    _: &OpenImportBrep, _: &ArtifactView<'_, Block3dSnapshot>, _: &ConfigView<'_, Block3dConfig>,
) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    Err(Fault::from("BRep picker requires its retained command"))
}
