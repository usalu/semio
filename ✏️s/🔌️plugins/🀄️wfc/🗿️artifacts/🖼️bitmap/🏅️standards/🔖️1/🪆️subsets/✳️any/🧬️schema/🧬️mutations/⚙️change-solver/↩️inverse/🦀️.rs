//! ↩️ Inverse for `ChangeSolver` — restores the prior solver settings when they changed.

use crate::schema::snapshot::BitmapSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::change_solver::change_solver;

pub fn inverse<Op>(payload: &super::ChangeSolver, base: &BitmapSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::change_solver::ChangeSolver>,
{
    Ok(if payload.solver == base.solver { Vec::new() } else { vec![change_solver(base.solver.clone())] })
}
