//! 🗂️ Declares the retained file-picker command for original Semio BRep files.

use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use crate::config::{Block5dConfig, Block5dConfigMutation};
use semio_s_artifact_block_5d_model::Block5dSnapshot;
use semio_s_artifact_block_5d_mutations::Block5dMutation;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "openImportBrep")]
pub struct OpenImportBrep {}

pub fn handle(
    _: &OpenImportBrep, _: &ArtifactView<'_, Block5dSnapshot>, _: &ConfigView<'_, Block5dConfig>,
) -> Result<Emit<Block5dMutation, Block5dConfigMutation>, Fault> {
    Err(Fault::from("BRep picker requires its retained command"))
}
