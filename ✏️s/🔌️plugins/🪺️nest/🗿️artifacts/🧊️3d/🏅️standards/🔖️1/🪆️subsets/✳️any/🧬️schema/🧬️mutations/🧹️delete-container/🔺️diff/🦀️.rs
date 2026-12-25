//! 🔺️ Sparse delta of `delete-container`.

use crate::schema::mutations::{missing, outcome};
use crate::diff::{Nest3dContainersDelta, Nest3dDiff, Nest3dPlacementsDelta};
use crate::schema::snapshot::Nest3dSnapshot;

pub fn diff(payload: &super::DeleteContainer, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
    if base.container(&payload.id).is_none() {
        return missing("container", &payload.id);
    }
    let containers: Vec<_> = base.containers.iter().filter(|container| container.id != payload.id).cloned().collect();
    let placements: Vec<_> = base.placements.iter().filter(|row| row.container_id != payload.id).cloned().collect();
    outcome(Nest3dDiff { containers: Nest3dContainersDelta::between(&base.containers, &containers), placements: Nest3dPlacementsDelta::between(&base.placements, &placements), ..Default::default() })
}
