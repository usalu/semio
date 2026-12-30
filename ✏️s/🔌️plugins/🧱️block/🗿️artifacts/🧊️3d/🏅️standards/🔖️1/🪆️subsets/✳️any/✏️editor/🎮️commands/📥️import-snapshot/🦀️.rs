//! 📥️ `import-snapshot` command: JSON, text or ZIP replaces the whole block, a mesh file adds one representation.

use semio_s_artifact_block_3d_io_read::deserializers::artifacts::{json::v_rfc8259::any::from_json_text, txt::v_utf_8::any::from_dsl_text, zip::v2_0::any::{block_from_archive, block_from_archive_json, from_zip_bytes, is_block_document}};
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use crate::set_active_example::load_document_effect;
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
pub fn import_emit(payload: &ImportSnapshot, snapshot: &Block3dSnapshot) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Refusal> {
    let loaded = match opened(&payload.name, &payload.payload)? {
        Upload::Part(bytes) => {
            let existing: Vec<&str> = snapshot.representations.iter().map(|representation| representation.id.as_str()).collect();
            let representation = part_representation(&payload.name, &bytes, &existing)?;
            return Ok(Emit::mutations(vec![semio_s_artifact_block_3d_mut_representations::create_representation::create_representation(representation)]));
        }
        Upload::Archive(bytes) => from_zip_bytes(&bytes),
        Upload::Document(text) if text.trim_start().starts_with('{') => from_json_text(&text),
        Upload::Document(text) => from_dsl_text(&text),
    };
    publish_document(loaded.map_err(|_| Refusal::Unreadable)?, snapshot)
}

fn publish_document(document: Block3dSnapshot, snapshot: &Block3dSnapshot) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Refusal> {
    if !semio_s_artifact_block_3d_model::has_derived_catalog_reference(&document) {
        return Err(Refusal::InvalidCatalogReference);
    }
    Ok(if document.same_document(snapshot) { Emit::effect(identical_import_effect()) } else { Emit::effect(load_document_effect(&document)) })
}

/// 📥️ The import, or the notice of why it was refused in the view's language.
pub fn import_answer(payload: &ImportSnapshot, snapshot: &Block3dSnapshot, locale: &str) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    Ok(file_answer(import_emit(payload, snapshot), locale))
}

pub use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::{ZipExpansion, ZipExpansionGrant, ZipExpansionStorage};
use semio_s_artifact_block_3d_io_write::serializers::artifacts::zip::v2_0::any::ZIP_EXPANDED_BYTES;

/// 📐️ Starts a resumable Block ZIP read with the native member and expanded-byte limits.
pub fn zip_expansion(bytes: usize) -> Result<ZipExpansion, Refusal> {
    ZipExpansion::new(bytes, 1024, ZIP_EXPANDED_BYTES).map_err(|_| Refusal::Unreadable)
}

/// 🧺️ Selects the original document bodies while the ZIP reader checks all members.
pub fn keep_zip_member(name: &str) -> bool { is_block_document(name) }

/// 📦️ Publishes a fully decoded ZIP only after native document validation succeeds.
pub fn import_zip_answer(archive: &semio_s_artifact_stdio_zip::ZipSnapshot, snapshot: &Block3dSnapshot, locale: &str) -> Emit<Block3dMutation, Block3dConfigMutation> {
    file_answer(block_from_archive(archive).map_err(|_| Refusal::Unreadable).and_then(|document| publish_document(document, snapshot)), locale)
}

pub use semio_s_artifact_block_3d_io_read::deserializers::artifacts::zip::v2_0::any::archive_json_document;

/// 🧬️ Publishes JSON parsed by the retained archive job after verifying its paired document.
pub fn import_zip_json_answer(archive: &semio_s_artifact_stdio_zip::ZipSnapshot, raw: semio_framework_value::DslValue, snapshot: &Block3dSnapshot, locale: &str) -> Emit<Block3dMutation, Block3dConfigMutation> {
    file_answer(block_from_archive_json(archive, raw).map_err(|_| Refusal::Unreadable).and_then(|document| publish_document(document, snapshot)), locale)
}

/// 🌐️ Routes native file refusals through the mounted view's locale.
pub fn file_answer(result: Result<Emit<Block3dMutation, Block3dConfigMutation>, Refusal>, locale: &str) -> Emit<Block3dMutation, Block3dConfigMutation> {
    result.unwrap_or_else(|refusal| language(locale).map_or_else(Emit::default, |language| Emit::effect(Effect::Notify { message: refusal.message(language).to_string() })))
}

pub fn handle(payload: &ImportSnapshot, doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    import_answer(payload, doc.snapshot, "")
}
