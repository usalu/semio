//! ↩️ `change-stated-zero` — undo restores BASE's reason, or removes the statement BASE did not hold.

use crate::change_stated_zero::ChangeStatedZero;
use crate::remove_stated_zero::RemoveStatedZero;
use semio_s_artifact_norm_din18599_model::Din18599Snapshot;

//#region 🔖️Inverse
pub fn inverse<Op>(payload: &ChangeStatedZero, base: &Din18599Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_stated_zero::ChangeStatedZero> + From<crate::remove_stated_zero::RemoveStatedZero> {
    Ok(vec![match base.stated().iter().find(|statement| statement.path == payload.path) {
        Some(statement) => Op::from(ChangeStatedZero { path: statement.path.clone(), new_reason: statement.reason.clone() }),
        None => Op::from(RemoveStatedZero { path: payload.path.clone() }),
    }])
}
//#endregion 🔖️Inverse
