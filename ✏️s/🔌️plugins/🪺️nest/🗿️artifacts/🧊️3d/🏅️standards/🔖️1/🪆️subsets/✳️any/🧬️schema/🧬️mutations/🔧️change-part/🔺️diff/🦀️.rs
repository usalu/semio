//! 🔺️ Sparse delta of `change-part`.

use crate::schema::mutations::{invalid, missing, no_op, outcome};
use crate::diff::{Nest3dDiff, Nest3dPartsDelta, Nest3dPlacementsDelta};
use crate::schema::snapshot::Nest3dSnapshot;

pub fn diff(payload: &super::ChangePart, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
    let Some(old) = base.part(&payload.part.id) else { return missing("part", &payload.part.id) };
    if let Err(reason) = payload.part.validate() {
        return invalid(reason, &payload.part.id);
    }
    if *old == payload.part {
        return no_op(format!("Part \"{}\" already has these values.", payload.part.id));
    }
    let parts: Vec<_> = base.parts.iter().map(|part| if part.id == payload.part.id { payload.part.clone() } else { part.clone() }).collect();
    let placements: Vec<_> = base.placements.iter().filter(|row| row.part_id != payload.part.id || row.copy < payload.part.quantity).cloned().collect();
    outcome(Nest3dDiff { parts: Nest3dPartsDelta::between(&base.parts, &parts), placements: Nest3dPlacementsDelta::between(&base.placements, &placements), ..Default::default() })
}
