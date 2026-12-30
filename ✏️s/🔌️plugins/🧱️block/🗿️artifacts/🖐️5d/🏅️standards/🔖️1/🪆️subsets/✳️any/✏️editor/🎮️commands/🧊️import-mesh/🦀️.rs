//! 🧊️ `import-mesh` command: one picked or dropped mesh file becomes one representation that can be undone.

use crate::config::{Block5dConfig, Block5dConfigMutation};
use semio_s_artifact_block_5d_model::Block5dSnapshot;
use semio_s_artifact_block_5d_mutations::Block5dMutation;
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
pub fn import_mesh_emit(payload: &ImportMesh, snapshot: &Block5dSnapshot) -> Result<Emit<Block5dMutation, Block5dConfigMutation>, Refusal> {
    let existing: Vec<&str> = snapshot.representations.iter().map(|representation| representation.id.as_str()).collect();
    let representation = picked_mesh(&payload.name, &payload.payload, &existing)?;
    Ok(Emit::mutations(vec![semio_s_artifact_block_5d_mut_representations::create_representation::create_representation(representation)]))
}

/// 🌐️ The edit, or the notice of why the file was refused, in the view's language; a mesh kept beside the document says so.
pub fn import_mesh_answer(payload: &ImportMesh, snapshot: &Block5dSnapshot, locale: &str) -> Emit<Block5dMutation, Block5dConfigMutation> {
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

pub fn handle(payload: &ImportMesh, doc: &ArtifactView<'_, Block5dSnapshot>, _cfg: &ConfigView<'_, Block5dConfig>) -> Result<Emit<Block5dMutation, Block5dConfigMutation>, Fault> {
    Ok(import_mesh_answer(payload, doc.snapshot, ""))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_byte_file_reference_publishes_only_as_a_mesh_within_the_limit() {
        let snapshot = Block5dSnapshot::default();
        let url = |length: u64| format!("semio-blob:{}:{length}b", "a".repeat(64));
        let refused = [("document.zip", url(900_001), Refusal::MeshUnsupported), ("part.glb", url(0), Refusal::Unreadable), ("part.glb", url(64 * 1024 * 1024 + 1), Refusal::MeshTooLarge), ("part.glb", "semio-blob:short".into(), Refusal::Unreadable), ("part.glb", "semio-refused:too-large".into(), Refusal::MeshTooLarge)];
        for (name, payload, expected) in refused {
            assert_eq!(import_mesh_emit(&ImportMesh { name: name.into(), payload }, &snapshot).err(), Some(expected), "{name}");
        }
        let input = ImportMesh { name: "part.glb".into(), payload: url(900_001) };
        let answer = import_mesh_answer(&input, &snapshot, "en");
        assert_eq!(answer.artifact_mutations.len(), 1);
        assert_eq!(answer.effects.len(), 1);
    }

    #[test]
    fn inline_mesh_yields_one_representation() {
        let snapshot = Block5dSnapshot::default();
        let payload = "data:text/plain;base64,diAwIDAgMAp2IDEgMCAwCnYgMCAxIDAKZiAxIDIgMwo=";
        let input = ImportMesh { name: "triangle.obj".into(), payload: payload.into() };
        let emit = import_mesh_emit(&input, &snapshot).unwrap();
        let [Block5dMutation::CreateRepresentation(created)] = emit.artifact_mutations.as_slice() else { panic!("expected one representation edit") };
        assert_eq!(created.representation.name, "triangle");
        assert!(created.representation.mesh_url.as_deref().is_some_and(|url| url.starts_with("data:model/gltf-binary;base64,")));
        assert!(emit.effects.is_empty());
    }
}
