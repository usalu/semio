//! 🩹️ Block 3D play app command — `patch-representation`.

use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_block_3d_mut_representations::rename_representation::rename_representation;
use semio_s_artifact_block_3d_mut_representations::change_representation_lod::change_representation_lod;
use semio_s_artifact_block_3d_mut_representations::change_representation_description::change_representation_description;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_block_3d_mut_representations::change_representation_mesh_url::change_representation_mesh_url;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "patchRepresentation")]
pub struct PatchRepresentation {
    pub id: String,
    pub field: String,
    pub value: String,
}

pub fn handle(payload: &PatchRepresentation, doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    if !doc.snapshot.representations.iter().any(|representation| representation.id == payload.id) {
        return Ok(Emit::default());
    }
    let mutation = match payload.field.as_str() {
        "name" => rename_representation(payload.id.clone(), payload.value.clone()),
        "meshUrl" | "mesh_url" => change_representation_mesh_url(payload.id.clone(), if payload.value.is_empty() { None } else { Some(payload.value.clone()) }),
        "lod" => change_representation_lod(payload.id.clone(), if payload.value.is_empty() { None } else { Some(payload.value.clone()) }),
        "description" => change_representation_description(payload.id.clone(), payload.value.clone()),
        _ => return Ok(Emit::default()),
    };
    Ok(Emit::mutations(vec![mutation]))
}
