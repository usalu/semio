//! 🔺️ `remove-stated-zero` — sparse diff construction.

use crate::remove_stated_zero::RemoveStatedZero;
use semio_s_artifact_norm_din18599_diff::Din18599Diff;
use semio_s_artifact_norm_din18599_model::Din18599Snapshot;
use semio_s_plugin_norm_compliance::StatedZerosRows;

//#region 🔖️Diff
pub fn diff(payload: &RemoveStatedZero, base: &Din18599Snapshot) -> protocol::MutationOutcome<Din18599Diff> {
    if !base.stated().iter().any(|statement| statement.path == payload.path) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("No 0 is stated at \"{}\".", payload.path), [payload.path.clone()]);
    }
    protocol::MutationOutcome::new(Din18599Diff { stated_zeros: Some(StatedZerosRows::withdrawing(&payload.path)), ..Default::default() })
}
//#endregion 🔖️Diff
