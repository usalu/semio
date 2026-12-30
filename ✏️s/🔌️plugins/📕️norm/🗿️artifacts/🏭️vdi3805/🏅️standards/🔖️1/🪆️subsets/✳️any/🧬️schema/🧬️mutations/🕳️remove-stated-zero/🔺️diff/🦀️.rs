//! 🔺️ `remove-stated-zero` — sparse diff construction.

use crate::remove_stated_zero::RemoveStatedZero;
use semio_s_artifact_norm_vdi3805_diff::Vdi3805Diff;
use semio_s_artifact_norm_vdi3805_model::Vdi3805Snapshot;
use semio_s_plugin_norm_compliance::StatedZerosRows;

//#region 🔖️Diff
pub fn diff(payload: &RemoveStatedZero, base: &Vdi3805Snapshot) -> protocol::MutationOutcome<Vdi3805Diff> {
    if !base.stated().iter().any(|statement| statement.path == payload.path) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("No 0 is stated at \"{}\".", payload.path), [payload.path.clone()]);
    }
    protocol::MutationOutcome::new(Vdi3805Diff { stated_zeros: Some(StatedZerosRows::withdrawing(&payload.path)), ..Default::default() })
}
//#endregion 🔖️Diff
