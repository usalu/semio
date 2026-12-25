//! 🔺️ Sparse delta of `delete-part`.

use crate::schema::mutations::{missing, outcome};
use crate::diff::{Nest3dDiff, Nest3dPartsDelta, Nest3dPlacementsDelta};
use crate::schema::snapshot::Nest3dSnapshot;

pub fn diff(payload: &super::DeletePart, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
    if base.part(&payload.id).is_none() {
        return missing("part", &payload.id);
    }
    let parts: Vec<_> = base.parts.iter().filter(|part| part.id != payload.id).cloned().collect();
    let placements: Vec<_> = base.placements.iter().filter(|row| row.part_id != payload.id).cloned().collect();
    outcome(Nest3dDiff { parts: Nest3dPartsDelta::between(&base.parts, &parts), placements: Nest3dPlacementsDelta::between(&base.placements, &placements), ..Default::default() })
}
