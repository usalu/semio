//! ↩️ Inverse for `ChangeSolver` — the base's previous settings, so undo restores them exactly.

use crate::schema::snapshot::Wfc2dSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::change_solver::change_solver;

pub fn inverse<Op>(_payload: &super::ChangeSolver, base: &Wfc2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::change_solver::ChangeSolver>,
{
    Ok(vec![change_solver(base.solver)])
}
