//! 🔺️ `change-object-smooth-shading` — sparse diff construction: one-field object patch. Warning
//! `no-op` when absent, Warning `no-op` when the flag is unchanged.

use super::ChangeObjectSmoothShading;
use semio_s_artifact_lowpoly_lowpoly_model_diff::diff_objects_patch;
use semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyDiff;
use semio_s_artifact_lowpoly_lowpoly_model::{snapshot::LowpolyObjectPatch, snapshot::LowpolySnapshot};

//#region 🔖️Diff
pub fn diff(payload: &ChangeObjectSmoothShading, base: &LowpolySnapshot) -> protocol::MutationOutcome<LowpolyDiff> {
    let Some(existing) = base.objects.iter().find(|object| object.id == payload.id) else {
        return semio_s_artifact_lowpoly_lowpoly_model_diff::lowpoly_vanished_target(&payload.id, format!("Object \"{}\" does not exist.", payload.id));
    };
    if existing.smooth_shading == payload.new_smooth_shading {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Object \"{}\" smooth shading is already {}.", payload.id, payload.new_smooth_shading));
    }
    protocol::MutationOutcome::new(diff_objects_patch(payload.id.clone(), LowpolyObjectPatch { smooth_shading: Some(payload.new_smooth_shading), ..LowpolyObjectPatch::default() }))
}
//#endregion 🔖️Diff
