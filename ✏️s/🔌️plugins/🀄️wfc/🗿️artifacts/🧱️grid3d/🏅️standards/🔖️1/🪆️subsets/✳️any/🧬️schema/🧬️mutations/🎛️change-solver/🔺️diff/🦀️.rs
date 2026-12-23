//! 🔺️ Sparse diff builder for `ChangeSolver` — one optional absolute `solver` lane over
//! `Grid3dSnapshot`, never a whole-snapshot capture.

use crate::diff::Grid3dDiff;
use crate::schema::snapshot::*;

pub fn diff(payload: &super::ChangeSolver, base: &Grid3dSnapshot) -> protocol::MutationOutcome<Grid3dDiff> {
    let settings = payload.settings();
    if let Some(refusal) = settings.refusal() {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Solver settings are refused: {refusal}. / Die Löser-Einstellungen werden abgelehnt: {refusal}."), ["solver".to_string()]);
    }
    if base.solver == settings {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Solver settings are already these. / Die Löser-Einstellungen sind bereits diese.".to_string());
    }
    protocol::MutationOutcome::new(Grid3dDiff { solver: Some(settings), ..Default::default() })
}
