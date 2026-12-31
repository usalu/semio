//! ↩️ Restores geometry without changing current metadata or quantity.
use super::ChangePart;
use crate::schema::snapshot::Nest3dSnapshot;

pub fn inverse<Op>(payload: &ChangePart, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where Op: From<ChangePart> {
    let Some(old) = base.part(&payload.id).filter(|old| old.shape == payload.expected && old.shape != payload.shape) else { return Ok(Vec::new()) };
    let mut changed = old.clone();
    changed.shape = payload.shape.clone();
    if changed.validate().is_err() { return Ok(Vec::new()); }
    Ok(vec![ChangePart { id: payload.id.clone(), expected: changed.shape, shape: old.shape.clone() }.into()])
}
