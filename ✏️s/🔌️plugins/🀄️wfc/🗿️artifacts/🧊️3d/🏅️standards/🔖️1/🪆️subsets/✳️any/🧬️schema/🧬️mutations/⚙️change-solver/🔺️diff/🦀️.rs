//! 🔺️ Sparse diff builder for `ChangeSolver` — the whole settings record as one absolute scalar, never a snapshot capture.

use crate::diff::Wfc3dDiff;
use crate::schema::snapshot::Wfc3dSnapshot;

pub fn diff(payload: &super::ChangeSolver, base: &Wfc3dSnapshot) -> protocol::MutationOutcome<Wfc3dDiff> {
    if let Err(reason) = payload.solver.validate() {
        return protocol::MutationOutcome::fatal("mutation.invariant", reason, Vec::<String>::new());
    }
    if base.solver == payload.solver {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The solver settings are already these.");
    }
    protocol::MutationOutcome::new(Wfc3dDiff { solver: Some(payload.solver), ..Default::default() })
}
