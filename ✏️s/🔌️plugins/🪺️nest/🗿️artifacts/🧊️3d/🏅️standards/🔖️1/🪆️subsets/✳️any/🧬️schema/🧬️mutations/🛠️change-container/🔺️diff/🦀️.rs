//! 🔺️ Sparse delta of `change-container`.

use crate::schema::mutations::{invalid, missing, no_op, outcome};
use crate::diff::{Nest3dContainerPatch, Nest3dContainersModification, Nest3dDiff};
use crate::schema::snapshot::Nest3dSnapshot;

pub fn diff(payload: &super::ChangeContainer, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
    let Some(old) = base.container(&payload.id) else { return missing("container", &payload.id) };
    if old.shape != payload.expected { return invalid("container shape changed".into(), &payload.id); }
    if old.shape == payload.shape {
        return no_op(format!("Container \"{}\" already has this shape.", payload.id));
    }
    if let Err(reason) = old.validate_with_shape(&payload.shape) { return invalid(reason, &payload.id); }
    let mut diff = Nest3dDiff::default();
    diff.containers.modified.push(Nest3dContainersModification { id: payload.id.clone(), patch: Nest3dContainerPatch { shape: Some(payload.shape.clone()), ..Default::default() } });
    outcome(diff)
}
