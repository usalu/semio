//! ↩️ `remove-stated-zero` — undo states BASE's reason again; missing path ⇒ `Vec::new()`.

use crate::change_stated_zero::ChangeStatedZero;
use crate::remove_stated_zero::RemoveStatedZero;
use semio_s_artifact_norm_din18599_model::Din18599Snapshot;

//#region 🔖️Inverse
pub fn inverse<Op>(payload: &RemoveStatedZero, base: &Din18599Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_stated_zero::ChangeStatedZero> {
    Ok(base.stated().iter().find(|statement| statement.path == payload.path).map(|statement| Op::from(ChangeStatedZero { path: statement.path.clone(), new_reason: statement.reason.clone() })).into_iter().collect())
}
//#endregion 🔖️Inverse
