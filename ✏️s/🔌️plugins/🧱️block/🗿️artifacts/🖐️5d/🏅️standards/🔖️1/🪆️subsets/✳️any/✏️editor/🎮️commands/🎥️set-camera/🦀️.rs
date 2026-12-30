//! 🎥️ Block 5D play app command — `set-camera`: keeps the world camera in the config lane. The canvas view of the plan
//! window arrives through the same action; the reducer route writes it, because only it knows the sending window.

use crate::board_view::BlockBoardView;
use semio_s_artifact_block_5d_mutations::Block5dMutation;
use semio_s_artifact_block_5d_model::Block5dSnapshot;
use crate::config::{Block5dConfig, Block5dConfigMutation};
use semio_s_plugin_block::BlockCamera3d;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "setCamera")]
pub struct SetCamera {
    #[dsl(block)]
    pub camera: Option<BlockCamera3d>,
    #[dsl(block)]
    pub board: Option<BlockBoardView>,
}

pub fn handle(payload: &SetCamera, _doc: &ArtifactView<'_, Block5dSnapshot>, _cfg: &ConfigView<'_, Block5dConfig>) -> Result<Emit<Block5dMutation, Block5dConfigMutation>, Fault> {
    Ok(Emit::config(payload.camera.iter().map(|camera| Block5dConfigMutation::SetCamera { camera: camera.clone() }).collect()))
}
