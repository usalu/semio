//! 🗂️ `open-import-snapshot` command: the file picker that answers with `importSnapshot`.

use crate::config::{Block2dConfig, Block2dConfigMutation};
use semio_s_artifact_block_2d_model::Block2dSnapshot;
use semio_s_artifact_block_2d_mutations::Block2dMutation;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_plugin_block_exchange::open_effect;

/// 🔢️ The request id of this editor's file picker.
pub const BLOCK2D_IMPORT_REQUEST: u64 = 1_330;
/// 📁️ What the file picker and a drop take.
pub const BLOCK2D_IMPORT_EXTENSIONS: [&str; 7] = [".json", ".zip", ".txt", ".svg", ".dxf", ".dwg", ".pdf"];

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "openImportSnapshot")]
pub struct OpenImportSnapshot {}

pub fn handle(_payload: &OpenImportSnapshot, _doc: &ArtifactView<'_, Block2dSnapshot>, _cfg: &ConfigView<'_, Block2dConfig>) -> Result<Emit<Block2dMutation, Block2dConfigMutation>, Fault> {
    Ok(Emit::effect(open_effect(BLOCK2D_IMPORT_REQUEST, &BLOCK2D_IMPORT_EXTENSIONS)))
}
