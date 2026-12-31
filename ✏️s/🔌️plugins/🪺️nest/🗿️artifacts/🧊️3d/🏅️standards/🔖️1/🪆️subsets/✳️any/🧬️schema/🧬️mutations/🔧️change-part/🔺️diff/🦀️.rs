//! 🔺️ Sparse delta of `change-part`.

use crate::schema::mutations::{invalid, missing, no_op, outcome};
use crate::diff::{Nest3dPartPatch, Nest3dPartsModification, Nest3dDiff};
use crate::schema::snapshot::Nest3dSnapshot;

pub fn diff(payload: &super::ChangePart, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
    let Some(old) = base.part(&payload.id) else { return missing("part", &payload.id) };
    if old.shape != payload.expected { return invalid("part shape changed".into(), &payload.id); }
    if old.shape == payload.shape {
        return no_op(format!("Part \"{}\" already has this shape.", payload.id));
    }
    let mut changed = old.clone();
    changed.shape = payload.shape.clone();
    if let Err(reason) = changed.validate() { return invalid(reason, &payload.id); }
    let mut diff = Nest3dDiff::default();
    diff.parts.modified.push(Nest3dPartsModification { id: payload.id.clone(), patch: Nest3dPartPatch { shape: Some(changed.shape), ..Default::default() } });
    outcome(diff)
}
