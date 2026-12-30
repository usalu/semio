//! 🗂️ `open-import-snapshot` command: the file picker that answers with `importSnapshot`.

use semio_s_artifact_block_5d_model::Block5dSnapshot;
use semio_s_artifact_block_5d_mutations::Block5dMutation;
use crate::config::{Block5dConfig, Block5dConfigMutation};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_plugin_block_exchange::open_effect;

/// 🔢️ The request id of this editor's file picker.
pub const BLOCK5D_IMPORT_REQUEST: u64 = 1320;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "openImportSnapshot")]
pub struct OpenImportSnapshot {}

pub fn handle(_payload: &OpenImportSnapshot, _doc: &ArtifactView<'_, Block5dSnapshot>, _cfg: &ConfigView<'_, Block5dConfig>) -> Result<Emit<Block5dMutation, Block5dConfigMutation>, Fault> {
    Ok(Emit::effect(open_effect(BLOCK5D_IMPORT_REQUEST, &semio_s_plugin_block_exchange::DOCUMENT_EXTENSIONS)))
}
