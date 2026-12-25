//! 🔺️ Sparse diff builder for `ChangeSolver` — one solver lane write, guarded against settings the engine would clamp.

use crate::diff::BitmapDiff;
use crate::schema::snapshot::BitmapSnapshot;

pub fn diff(payload: &super::ChangeSolver, base: &BitmapSnapshot) -> protocol::MutationOutcome<BitmapDiff> {
    if let Some(reason) = payload.solver.refusal() {
        return protocol::MutationOutcome::fatal("mutation.invariant", reason.to_string(), ["solver".to_string()]);
    }
    if base.solver == payload.solver {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", crate::schema::snapshot::messages::SOLVER_HELD.with(&[]).to_string());
    }
    protocol::MutationOutcome::new(BitmapDiff { solver: Some(payload.solver.clone()), ..Default::default() })
}
