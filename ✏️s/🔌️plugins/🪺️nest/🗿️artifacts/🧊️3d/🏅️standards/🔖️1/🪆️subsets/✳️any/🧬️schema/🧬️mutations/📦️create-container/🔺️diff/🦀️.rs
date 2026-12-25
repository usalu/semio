//! 🔺️ Sparse delta of `create-container`.

use crate::schema::mutations::{duplicate, invalid, outcome};
use crate::diff::{Nest3dContainersDelta, Nest3dDiff};
use crate::schema::snapshot::Nest3dSnapshot;

pub fn diff(payload: &super::CreateContainer, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
    if base.container(&payload.container.id).is_some() {
        return duplicate("container", &payload.container.id);
    }
    if let Err(reason) = payload.container.validate() {
        return invalid(reason, &payload.container.id);
    }
    let mut containers = base.containers.clone();
    containers.push(payload.container.clone());
    containers.sort_by(|a, b| a.id.cmp(&b.id));
    outcome(Nest3dDiff { containers: Nest3dContainersDelta::between(&base.containers, &containers), ..Default::default() })
}
