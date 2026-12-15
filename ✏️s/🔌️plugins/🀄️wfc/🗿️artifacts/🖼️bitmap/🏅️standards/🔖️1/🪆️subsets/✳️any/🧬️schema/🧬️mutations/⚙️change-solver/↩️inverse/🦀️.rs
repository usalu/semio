//! ↩️ Inverse for `ChangeSolver` — restores the PRIOR solver settings from a real BASE lookup (the solver field
//! always exists, so this is never a no-op).

use crate::schema::snapshot::BitmapSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::change_solver::change_solver;

pub fn inverse<Op>(_payload: &super::ChangeSolver, base: &BitmapSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::change_solver::ChangeSolver>,
{
    Ok(vec![change_solver(base.solver)])
}
