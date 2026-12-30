//! 🔺️ `change-stated-zero` — sparse diff construction.

use crate::change_stated_zero::ChangeStatedZero;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;
use semio_s_plugin_norm_compliance::{StatedZero, StatedZerosRows};

//#region 🔖️Diff
pub fn diff(payload: &ChangeStatedZero, base: &En1998Snapshot) -> protocol::MutationOutcome<En1998Diff> {
    let statement = StatedZero { path: payload.path.clone(), reason: payload.new_reason.clone() };
    if base.stated().contains(&statement) {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("The 0 at \"{}\" is already stated with this reason.", payload.path));
    }
    protocol::MutationOutcome::new(En1998Diff { stated_zeros: Some(StatedZerosRows::stating(statement)), ..Default::default() })
}
//#endregion 🔖️Diff
