//! 🧊️ `import-mesh` command: one picked or dropped mesh file becomes one representation that can be undone.

use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_framework::kernel::Effect;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_plugin_block_exchange::{language, mesh_reference::{is_stored_mesh, picked_mesh}, Language, Refusal};

/// 🧊️ A mesh file the host read: its picked name and the `data:`, byte-file or refusal payload.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "importMesh")]
pub struct ImportMesh {
    #[value(default)]
    pub name: String,
    pub payload: String,
}

/// 📥️ The one representation edit a mesh file amounts to.
pub fn import_mesh_emit(payload: &ImportMesh, snapshot: &Block3dSnapshot) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Refusal> {
    let existing: Vec<&str> = snapshot.representations.iter().map(|representation| representation.id.as_str()).collect();
    let representation = picked_mesh(&payload.name, &payload.payload, &existing)?;
    Ok(Emit::mutations(vec![semio_s_artifact_block_3d_mut_representations::create_representation::create_representation(representation)]))
}

/// 🌐️ The edit, or the notice of why the file was refused, in the view's language; a mesh kept beside the document says so.
pub fn import_mesh_answer(payload: &ImportMesh, snapshot: &Block3dSnapshot, locale: &str) -> Emit<Block3dMutation, Block3dConfigMutation> {
    let language = language(locale);
    match import_mesh_emit(payload, snapshot) {
        Ok(mut emit) => {
            if let Some(language) = language.filter(|_| is_stored_mesh(&payload.payload)) {
                emit.effects.push(Effect::Notify { message: match language {
                    Language::En => format!("\"{}\" is stored beside the document in this browser; other people and devices may not see it.", payload.name),
                    Language::De => format!("„{}“ liegt neben dem Dokument in diesem Browser; andere Personen und Geräte sehen es möglicherweise nicht.", payload.name),
                } });
            }
            emit
        }
        Err(refusal) => language.map_or_else(Emit::default, |language| Emit::effect(Effect::Notify { message: refusal.message(language).to_string() })),
    }
}

pub fn handle(payload: &ImportMesh, doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    Ok(import_mesh_answer(payload, doc.snapshot, ""))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
