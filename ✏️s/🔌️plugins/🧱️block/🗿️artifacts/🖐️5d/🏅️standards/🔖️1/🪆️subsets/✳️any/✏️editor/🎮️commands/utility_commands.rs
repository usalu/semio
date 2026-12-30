//! 🎮️ Related Block5D commands.

pub mod set_camera {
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

}

pub mod edit {
//! 🎨️ 🎨️ Block 5D play app commands command — `edit`.

use semio_s_artifact_block_5d_mutations::Block5dMutation;
use semio_s_artifact_block_5d_model::Block5dSnapshot;
use crate::config::{Block5dConfig, Block5dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "edit")]
pub struct Edit {
    pub text: String,
}

pub fn handle(payload: &Edit, doc: &ArtifactView<'_, Block5dSnapshot>, _cfg: &ConfigView<'_, Block5dConfig>) -> Result<Emit<Block5dMutation, Block5dConfigMutation>, Fault> {
    match semio_framework_pack_json::from_json_str::<Block5dSnapshot>(&payload.text, semio_framework_pack_json::JsonMemberPolicy::Reject) {
        Ok(document) if &document != doc.snapshot => Ok(Emit::effect(crate::commands::set_active_example::load_document_effect(&document))),
        _ => Ok(Emit::default()),
    }
}

}

pub mod set_active_example {
//! 🎬️ Block 5D play app command — `set-active-example`.

//#region 🔖️ExampleIds
pub const BLOCK5D_EXAMPLE_FOREST_LEFT: &str = "hexagonal-cut-concrete-forest-left";
pub const BLOCK5D_EXAMPLE_CAPSULE: &str = "nakagin-capsule";
//#endregion 🔖️ExampleIds

//#region 🔖️LoadDocument
/// 🗃️ The whole-document load an example switch or a JSON edit answers with. A `LoadDocument` effect is NOT an edit:
/// it carries no mutation rows, no diff and no history row, so re-selecting the open example leaves `canUndo` false.
pub fn load_document_effect(document: &Block5dSnapshot) -> semio_framework::kernel::Effect {
    let pack = <Block5dSnapshot as pack::snapshot::ArtifactPack>::encode_pack(document);
    let spr = ::semio_framework_async::poll::resolve_ready(store::os_store::text_format::empty_document_spr("block5d", semio_s_artifact_block_5d_model::BLOCK_5D_SCHEMA));
    semio_framework::kernel::Effect::LoadDocument { pack, spr }
}
//#endregion 🔖️LoadDocument

use semio_s_artifact_block_5d_mutations::Block5dMutation;
use semio_s_artifact_block_5d_model::Block5dSnapshot;
use crate::config::{Block5dConfig, Block5dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "setActiveExample")]
pub struct SetActiveExample {
    pub id: String,
}

pub fn handle(payload: &SetActiveExample, doc: &ArtifactView<'_, Block5dSnapshot>, _cfg: &ConfigView<'_, Block5dConfig>) -> Result<Emit<Block5dMutation, Block5dConfigMutation>, Fault> {
    let example = match payload.id.as_str() {
        "" => Some(Block5dSnapshot::default()),
        BLOCK5D_EXAMPLE_FOREST_LEFT => semio_s_artifact_block_5d_io::text::snapshot::parse_dsl(semio_s_artifact_block_5d_io::text::snapshot::BLOCK5D_CONCRETE_FOREST_LEFT_EXAMPLE_TEXT).ok(),
        BLOCK5D_EXAMPLE_CAPSULE => semio_s_artifact_block_5d_io::text::snapshot::parse_dsl(semio_s_artifact_block_5d_io::text::snapshot::BLOCK5D_NAKAGIN_CAPSULE_EXAMPLE_TEXT).ok(),
        _ => None,
    };
    match example {
        Some(document) if &document != doc.snapshot => Ok(Emit::effect(load_document_effect(&document))),
        Some(_) => Ok(Emit::default()),
        None => Ok(Emit::default()),
    }
}

}
