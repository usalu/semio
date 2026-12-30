//! 🎥️ Block 2D play app command — `set-camera`: keeps the board window's canvas view. The reducer route writes it, because
//! only it knows the sending window.

use crate::board_view::BlockBoardView;
use crate::config::{Block2dConfig, Block2dConfigMutation};
use semio_s_artifact_block_2d_model::Block2dSnapshot;
use semio_s_artifact_block_2d_mutations::Block2dMutation;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "setCamera")]
pub struct SetCamera {
    #[dsl(block)]
    pub view: BlockBoardView,
}

pub fn handle(_payload: &SetCamera, _doc: &ArtifactView<'_, Block2dSnapshot>, _cfg: &ConfigView<'_, Block2dConfig>) -> Result<Emit<Block2dMutation, Block2dConfigMutation>, Fault> {
    Ok(Emit::default())
}
