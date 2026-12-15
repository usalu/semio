//! 🔺️ Sparse diff builder for `ChangeSolver` — the whole settings record as one absolute scalar, never a snapshot capture.

use crate::diff::Wfc2dDiff;
use crate::schema::snapshot::Wfc2dSnapshot;

pub fn diff(payload: &super::ChangeSolver, base: &Wfc2dSnapshot) -> protocol::MutationOutcome<Wfc2dDiff> {
    if let Err(reason) = payload.solver.validate() {
        return protocol::MutationOutcome::fatal("mutation.invariant", reason, Vec::<String>::new());
    }
    if base.solver == payload.solver {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The solver settings are already these.");
    }
    protocol::MutationOutcome::new(Wfc2dDiff { solver: Some(payload.solver), ..Default::default() })
}
