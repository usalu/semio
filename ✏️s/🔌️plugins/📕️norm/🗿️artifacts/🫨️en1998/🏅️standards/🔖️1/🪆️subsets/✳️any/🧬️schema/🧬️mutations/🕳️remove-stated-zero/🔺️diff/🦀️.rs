//! 🔺️ `remove-stated-zero` — sparse diff construction.

use crate::remove_stated_zero::RemoveStatedZero;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;
use semio_s_plugin_norm_compliance::StatedZerosRows;

//#region 🔖️Diff
pub fn diff(payload: &RemoveStatedZero, base: &En1998Snapshot) -> protocol::MutationOutcome<En1998Diff> {
    if !base.stated().iter().any(|statement| statement.path == payload.path) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("No 0 is stated at \"{}\".", payload.path), [payload.path.clone()]);
    }
    protocol::MutationOutcome::new(En1998Diff { stated_zeros: Some(StatedZerosRows::withdrawing(&payload.path)), ..Default::default() })
}
//#endregion 🔖️Diff
