//! 🧊️ Prepares a checked mesh as one representation edit.

use semio_s_artifact_block_3d_editor_config::{Block3dConfigMutation};
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::Emit;
use semio_s_plugin_block_exchange::{mesh_reference::{mesh_representation, VerifiedMeshRoot}, Refusal};

/// 🧊️ A mesh selected by an authorized host.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(deny_unknown_fields)]
#[dsl(keyword = "importMesh")]
pub struct ImportMesh {
    pub name: String,
    pub payload: String,
}

/// 📥️ Prepares one typed edit after the caller has retained any named byte-file tree.
pub fn import_mesh_emit(payload: &ImportMesh, snapshot: &Block3dSnapshot, original: Option<&VerifiedMeshRoot>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Refusal> {
    let existing: Vec<&str> = snapshot.representations.iter().map(|representation| representation.id.as_str()).collect();
    let representation = mesh_representation(&payload.name, &payload.payload, &existing, original)?;
    Ok(Emit::mutations(vec![semio_s_artifact_block_3d_mut_representations::create_representation::create_representation(representation)]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bare_reference_cannot_publish_a_representation() {
        let snapshot = Block3dSnapshot::default();
        let url = format!("semio-blob:{}:900001b", "a".repeat(64));
        let input = ImportMesh { name: "part.glb".into(), payload: url.clone() };
        assert!(import_mesh_emit(&input, &snapshot, None).is_err());
        assert!(import_mesh_emit(&ImportMesh { name: "document.zip".into(), payload: url }, &snapshot, None).is_err());
        assert!(snapshot.representations.is_empty());
    }

    #[test]
    fn inline_mesh_yields_one_representation() {
        let snapshot = Block3dSnapshot::default();
        let payload = "data:text/plain;base64,diAwIDAgMAp2IDEgMCAwCnYgMCAxIDAKZiAxIDIgMwo=";
        let input = ImportMesh { name: "triangle.obj".into(), payload: payload.into() };
        let emit = import_mesh_emit(&input, &snapshot, None).unwrap();
        let [Block3dMutation::CreateRepresentation(created)] = emit.artifact_mutations.as_slice() else { panic!("expected one representation edit") };
        assert_eq!(created.representation.name, "triangle");
        assert!(created.representation.mesh_url.as_deref().is_some_and(|url| url.starts_with("data:model/gltf-binary;base64,")));
        assert!(emit.effects.is_empty());
    }
}
