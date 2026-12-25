//! 🔺️ Sparse delta of `create-part`.

use crate::schema::mutations::{duplicate, invalid, outcome};
use crate::diff::{Nest3dDiff, Nest3dPartsDelta};
use crate::schema::snapshot::Nest3dSnapshot;

pub fn diff(payload: &super::CreatePart, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
    if base.part(&payload.part.id).is_some() {
        return duplicate("part", &payload.part.id);
    }
    if let Err(reason) = payload.part.validate() {
        return invalid(reason, &payload.part.id);
    }
    let mut parts = base.parts.clone();
    parts.push(payload.part.clone());
    parts.sort_by(|a, b| a.id.cmp(&b.id));
    outcome(Nest3dDiff { parts: Nest3dPartsDelta::between(&base.parts, &parts), ..Default::default() })
}
