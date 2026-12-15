//! ↩️ Inverse for `ChangeSolver` — the mutation list that carries the applied state back to `base`.

use crate::standards::v1::subsets::any::schema::mutations::change_solver::change_solver;
use crate::schema::snapshot::*;

pub fn inverse<Op>(payload: &super::ChangeSolver, base: &Grid3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::change_solver::ChangeSolver>,
{
    let _ = payload;
    Ok(vec![change_solver(base.solver.clone())])
}
