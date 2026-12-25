//! 🔺️ Sparse delta of `change-container`.

use crate::schema::mutations::{invalid, missing, no_op, outcome};
use crate::diff::{Nest3dContainersDelta, Nest3dDiff, Nest3dPlacementsDelta};
use crate::schema::snapshot::Nest3dSnapshot;

pub fn diff(payload: &super::ChangeContainer, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
    let Some(old) = base.container(&payload.container.id) else { return missing("container", &payload.container.id) };
    if let Err(reason) = payload.container.validate() {
        return invalid(reason, &payload.container.id);
    }
    if *old == payload.container {
        return no_op(format!("Container \"{}\" already has these values.", payload.container.id));
    }
    let containers: Vec<_> = base.containers.iter().map(|container| if container.id == payload.container.id { payload.container.clone() } else { container.clone() }).collect();
    let placements: Vec<_> = base.placements.iter().filter(|row| row.container_id != payload.container.id || row.container_copy < payload.container.quantity).cloned().collect();
    outcome(Nest3dDiff { containers: Nest3dContainersDelta::between(&base.containers, &containers), placements: Nest3dPlacementsDelta::between(&base.placements, &placements), ..Default::default() })
}
