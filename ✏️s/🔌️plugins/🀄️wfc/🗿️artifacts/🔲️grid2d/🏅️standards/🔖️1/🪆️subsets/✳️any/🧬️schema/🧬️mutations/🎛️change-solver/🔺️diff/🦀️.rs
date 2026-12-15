//! 🔺️ Sparse diff builder for `ChangeSolver` — one optional absolute `solver` lane over
//! `Grid2dSnapshot`, never a whole-snapshot capture.

use crate::diff::Grid2dDiff;
use crate::schema::snapshot::*;

pub fn diff(payload: &super::ChangeSolver, base: &Grid2dSnapshot) -> protocol::MutationOutcome<Grid2dDiff> {
    let settings = payload.settings();
    if let Some(refusal) = settings.refusal() {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Solver settings are refused: {refusal}."), ["solver".to_string()]);
    }
    if base.solver == settings {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Solver settings are already these.".to_string());
    }
    protocol::MutationOutcome::new(Grid2dDiff { solver: Some(settings), ..Default::default() })
}
