//! 🕸️ Mesh operations preserve independent source literals and the complete typed managed owner.

use super::CreateMesh;
use semio_s_artifact_lowpoly_lowpoly_model_diff::diff_objects_patch;
use semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyDiff;
use semio_s_artifact_lowpoly_lowpoly_model::{snapshot::LowpolyObjectPatch, snapshot::LowpolySnapshot};

//#region 🔖️Diff
pub fn diff(payload: &CreateMesh, base: &LowpolySnapshot) -> protocol::MutationOutcome<LowpolyDiff> {
    let Some(object) = base.objects.iter().find(|object| object.id == payload.id) else {
        return semio_s_artifact_lowpoly_lowpoly_model_diff::lowpoly_vanished_target(&payload.id, format!("Object \"{}\" does not exist.", payload.id));
    };
    if object.mesh_changed_since(payload.base.as_deref()) {
        return semio_s_artifact_lowpoly_lowpoly_model_diff::lowpoly_drifted_target(&payload.id, format!("The mesh of object \"{}\" changed since this edit was made.", payload.id));
    }
    protocol::MutationOutcome::new(diff_objects_patch(payload.id.clone(), LowpolyObjectPatch { mesh: Some(Some(store::os_store::artifact_child::ArtifactChild::new(payload.child_id.clone(), payload.target.clone()))), mesh_content: Some(payload.mesh_workspace.clone()), mesh_state:Some(payload.mesh_state.clone()), ..LowpolyObjectPatch::default() }))
}
//#endregion 🔖️Diff
