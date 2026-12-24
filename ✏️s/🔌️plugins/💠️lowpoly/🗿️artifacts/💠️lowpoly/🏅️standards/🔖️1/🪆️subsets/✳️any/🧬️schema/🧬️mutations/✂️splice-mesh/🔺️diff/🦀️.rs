//! 🔺️ `splice-mesh` — Warning `no-op` for an absent object or mesh, Warning `precondition-drifted` for a mesh that changed since, Fatal `invariant` for a delta that does not fit the
//! mesh, Warning `no-op` for an empty delta.

use super::SpliceMesh;
use semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyDiff;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;

//#region 🔖️Diff
pub fn diff(payload: &SpliceMesh, base: &LowpolySnapshot) -> protocol::MutationOutcome<LowpolyDiff> {
    let object_id = payload.object_id.as_str();
    let Some((object, state)) = base.objects.iter().find(|object| object.id == object_id).and_then(|object| object.mesh_state.as_ref().map(|state| (object, state))) else {
        return semio_s_artifact_lowpoly_lowpoly_model_diff::lowpoly_vanished_target(object_id, format!("Object \"{object_id}\" or its mesh does not exist."));
    };
    if object.mesh_changed_since(payload.base.as_deref()) {
        return semio_s_artifact_lowpoly_lowpoly_model_diff::lowpoly_drifted_target(object_id, format!("The mesh of object \"{object_id}\" changed since this edit was made."));
    }
    if payload.delta.is_empty() {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("The mesh of object \"{object_id}\" already is as described."));
    }
    if let Err(error) = payload.delta.apply(&mut state.clone()) {
        return protocol::MutationOutcome::fatal("mutation.invariant", error.to_string(), [object_id.to_string()]);
    }
    protocol::MutationOutcome::new(semio_s_artifact_lowpoly_lowpoly_model_diff::diff_mesh_delta(object_id.to_string(), payload.delta.clone()))
}
//#endregion 🔖️Diff
