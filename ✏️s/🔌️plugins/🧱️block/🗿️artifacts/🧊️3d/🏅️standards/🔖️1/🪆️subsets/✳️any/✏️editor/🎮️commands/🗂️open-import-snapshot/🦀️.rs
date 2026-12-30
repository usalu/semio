//! 🗂️ `open-import-snapshot` command: the file picker that answers with `importSnapshot`.

use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_plugin_block_exchange::open_effect;

/// 🔢️ The request id of this editor's file picker.
pub const BLOCK3D_IMPORT_REQUEST: u64 = 1310;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "openImportSnapshot")]
pub struct OpenImportSnapshot {}

pub fn handle(_payload: &OpenImportSnapshot, _doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    Ok(Emit::effect(open_effect(BLOCK3D_IMPORT_REQUEST, &semio_s_plugin_block_exchange::DOCUMENT_EXTENSIONS)))
}
