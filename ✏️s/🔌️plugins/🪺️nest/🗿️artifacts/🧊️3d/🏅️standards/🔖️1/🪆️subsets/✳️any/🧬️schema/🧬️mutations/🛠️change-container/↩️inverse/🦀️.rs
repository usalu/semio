//! ↩️ Restores geometry without changing current metadata or quantity.
use super::ChangeContainer;
use crate::schema::snapshot::Nest3dSnapshot;

pub fn inverse<Op>(payload: &ChangeContainer, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where Op: From<ChangeContainer> {
    let Some(old) = base.container(&payload.id).filter(|old| old.shape == payload.expected && old.shape != payload.shape) else { return Ok(Vec::new()) };
    if old.validate_with_shape(&payload.shape).is_err() { return Ok(Vec::new()); }
    Ok(vec![ChangeContainer { id: payload.id.clone(), expected: payload.shape.clone(), shape: old.shape.clone() }.into()])
}
