//! 🔺️ `rename-object` — sparse diff construction: one-field object patch on `name`. Warning
//! `no-op` when absent, Warning `no-op` when the new name equals the old (object `name` is a
//! non-unique display string, not a key, so no `duplicate-id` case applies here).

use super::RenameObject;
use semio_s_artifact_lowpoly_lowpoly_model_diff::diff_objects_patch;
use semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyDiff;
use semio_s_artifact_lowpoly_lowpoly_model::{snapshot::LowpolyObjectPatch, snapshot::LowpolySnapshot};

//#region 🔖️Diff
pub fn diff(payload: &RenameObject, base: &LowpolySnapshot) -> protocol::MutationOutcome<LowpolyDiff> {
    let Some(existing) = base.objects.iter().find(|object| object.id == payload.id) else {
        return semio_s_artifact_lowpoly_lowpoly_model_diff::lowpoly_vanished_target(&payload.id, format!("Object \"{}\" does not exist.", payload.id));
    };
    if existing.name == payload.new_name {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Object \"{}\" is already named \"{}\".", payload.id, payload.new_name));
    }
    protocol::MutationOutcome::new(diff_objects_patch(payload.id.clone(), LowpolyObjectPatch { name: Some(payload.new_name.clone()), ..LowpolyObjectPatch::default() }))
}
//#endregion 🔖️Diff
