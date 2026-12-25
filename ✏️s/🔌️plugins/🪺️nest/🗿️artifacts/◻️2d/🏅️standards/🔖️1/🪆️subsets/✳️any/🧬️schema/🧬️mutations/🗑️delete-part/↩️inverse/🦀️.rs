//! ↩️ Exact inverse of `delete-part`; empty when the mutation changes nothing.

use crate::standards::v1::subsets::any::schema::mutations::create_part::CreatePart;
use crate::standards::v1::subsets::any::schema::mutations::support::{restore};
use crate::standards::v1::subsets::any::schema::mutations::move_placements::MovePlacements;
use crate::schema::snapshot::Nest2dSnapshot;

/// ↩️ The mutations that restore `base`, listed in undo order: the engine applies them last first.
pub fn inverse<Op>(payload: &super::DeletePart, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<CreatePart> + From<MovePlacements>,
{
    let Ok(next) = super::diff::successor(payload, base) else { return Ok(Vec::new()) };
    if next == *base {
        return Ok(Vec::new());
    }
    let Some(old) = base.parts.iter().find(|part| part.id == payload.id) else { return Ok(Vec::new()) };
    let mut steps: Vec<Op> = restore(base, &next).into_iter().collect();
    steps.push(CreatePart { part: old.clone() }.into());
    Ok(steps)
}
