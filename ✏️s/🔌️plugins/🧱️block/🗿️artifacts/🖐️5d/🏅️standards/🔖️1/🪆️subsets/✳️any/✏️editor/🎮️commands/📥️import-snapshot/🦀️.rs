//! 📥️ `import-snapshot` command: JSON, text or ZIP replaces the whole block, a mesh file adds one representation.

use semio_s_artifact_block_5d_io_read::deserializers::artifacts::{json::v_rfc8259::any::from_json_text, txt::v_utf_8::any::from_dsl_text, zip::v2_0::any::from_zip_bytes};
use semio_s_artifact_block_5d_model::Block5dSnapshot;
use semio_s_artifact_block_5d_mutations::Block5dMutation;
use crate::config::{Block5dConfig, Block5dConfigMutation};
use crate::commands::set_active_example::load_document_effect;
use semio_framework::kernel::Effect;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_plugin_block_exchange::{identical_import_effect, language, opened, part_representation, Refusal, Upload};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "importSnapshot")]
pub struct ImportSnapshot {
    #[value(default)]
    pub name: String,
    pub payload: String,
}

/// 📥️ The edit or document load one opened file amounts to.
pub fn import_emit(payload: &ImportSnapshot, snapshot: &Block5dSnapshot) -> Result<Emit<Block5dMutation, Block5dConfigMutation>, Refusal> {
    let loaded = match opened(&payload.name, &payload.payload)? {
        Upload::Part(bytes) => {
            let existing: Vec<&str> = snapshot.representations.iter().map(|representation| representation.id.as_str()).collect();
            let representation = part_representation(&payload.name, &bytes, &existing)?;
            return Ok(Emit::mutations(vec![semio_s_artifact_block_5d_mut_representations::create_representation::create_representation(representation)]));
        }
        Upload::Archive(bytes) => from_zip_bytes(&bytes),
        Upload::Document(text) if text.trim_start().starts_with('{') => from_json_text(&text),
        Upload::Document(text) => from_dsl_text(&text),
    };
    let document = loaded.map_err(|_| Refusal::Unreadable)?;
    Ok(if &document == snapshot { Emit::effect(identical_import_effect()) } else { Emit::effect(load_document_effect(&document)) })
}

/// 📥️ The import, or the notice of why it was refused in the view's language.
pub fn import_answer(payload: &ImportSnapshot, snapshot: &Block5dSnapshot, locale: &str) -> Result<Emit<Block5dMutation, Block5dConfigMutation>, Fault> {
    Ok(match import_emit(payload, snapshot) {
        Ok(emit) => emit,
        Err(refusal) => language(locale).map_or_else(Emit::default, |language| Emit::effect(Effect::Notify { message: refusal.message(language).to_string() })),
    })
}

pub fn handle(payload: &ImportSnapshot, doc: &ArtifactView<'_, Block5dSnapshot>, _cfg: &ConfigView<'_, Block5dConfig>) -> Result<Emit<Block5dMutation, Block5dConfigMutation>, Fault> {
    import_answer(payload, doc.snapshot, "")
}
