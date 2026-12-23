//! 🔺️ `rotate-object` — sparse diff construction: whole-transform patch with only `rotation` changed.
//! Warning `no-op` when absent, Warning `no-op` when already at that rotation, Fatal
//! `invariant` when the rotation is non-finite.

use super::RotateObject;
use semio_s_artifact_lowpoly_lowpoly_model_diff::diff_objects_patch;
use semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyDiff;
use semio_s_artifact_lowpoly_lowpoly_model::{snapshot::LowpolyObjectPatch, snapshot::LowpolySnapshot};

//#region 🔖️Diff
pub fn diff(payload: &RotateObject, base: &LowpolySnapshot) -> protocol::MutationOutcome<LowpolyDiff> {
    let Some(existing) = base.objects.iter().find(|object| object.id == payload.id) else {
        return semio_s_artifact_lowpoly_lowpoly_model_diff::lowpoly_vanished_target(&payload.id, format!("Object \"{}\" does not exist.", payload.id));
    };
    if payload.new_rotation.iter().any(|value| !value.is_finite()) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Object \"{}\" rotation must be finite, got {:?}.", payload.id, payload.new_rotation), [payload.id.clone()]);
    }
    if existing.transform.rotation == payload.new_rotation {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Object \"{}\" is already at rotation {:?}.", payload.id, payload.new_rotation));
    }
    protocol::MutationOutcome::new(diff_objects_patch(payload.id.clone(), LowpolyObjectPatch { rotation: Some(payload.new_rotation), ..LowpolyObjectPatch::default() }))
}
//#endregion 🔖️Diff
