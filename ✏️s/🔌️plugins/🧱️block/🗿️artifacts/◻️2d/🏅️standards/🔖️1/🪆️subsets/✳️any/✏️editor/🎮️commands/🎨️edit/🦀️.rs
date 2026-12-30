//! 🎨️ `edit` command: the whole document from JSON text.

use semio_s_artifact_block_2d_mutations::Block2dMutation;
use semio_s_artifact_block_2d_model::Block2dSnapshot;
use crate::config::{Block2dConfig, Block2dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "edit")]
pub struct Edit {
    pub text: String,
}

/// 📖️ The document a JSON text states, in the exported spelling or with plain numbers.
pub fn parsed(text: &str) -> Option<Block2dSnapshot> {
    semio_s_artifact_block_2d_io_read::deserializers::artifacts::json::v_rfc8259::any::from_json_text(text).ok().or_else(|| semio_framework_pack_json::from_json_str::<Block2dSnapshot>(text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok())
}

pub fn handle(payload: &Edit, doc: &ArtifactView<'_, Block2dSnapshot>, _cfg: &ConfigView<'_, Block2dConfig>) -> Result<Emit<Block2dMutation, Block2dConfigMutation>, Fault> {
    match parsed(&payload.text) {
        Some(document) if &document != doc.snapshot => Ok(Emit::effect(crate::commands::set_active_example::load_document_effect(&document))),
        _ => Ok(Emit::default()),
    }
}
