//! 🔺️ `change-stated-zero` — sparse diff construction.

use crate::change_stated_zero::ChangeStatedZero;
use semio_s_artifact_norm_vdi3805_diff::Vdi3805Diff;
use semio_s_artifact_norm_vdi3805_model::Vdi3805Snapshot;
use semio_s_plugin_norm_compliance::{StatedZero, StatedZerosRows};

//#region 🔖️Diff
pub fn diff(payload: &ChangeStatedZero, base: &Vdi3805Snapshot) -> protocol::MutationOutcome<Vdi3805Diff> {
    let statement = StatedZero { path: payload.path.clone(), reason: payload.new_reason.clone() };
    if base.stated().contains(&statement) {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("The 0 at \"{}\" is already stated with this reason.", payload.path));
    }
    protocol::MutationOutcome::new(Vdi3805Diff { stated_zeros: Some(StatedZerosRows::stating(statement)), ..Default::default() })
}
//#endregion 🔖️Diff
