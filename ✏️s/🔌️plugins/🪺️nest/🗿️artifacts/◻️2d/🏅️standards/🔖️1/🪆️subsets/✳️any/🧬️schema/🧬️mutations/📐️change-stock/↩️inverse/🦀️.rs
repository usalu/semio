//! ↩️ A field-scoped inverse of the stock edit.

use crate::schema::snapshot::{stock, Nest2dSnapshot};
use super::ChangeStock;

/// ↩️ Restores only the stock field changed by the forward edit.
pub fn inverse<Op>(payload: &ChangeStock, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<ChangeStock>,
{
    let Some(current) = stock(base, &payload.id) else { return Ok(Vec::new()); };
    let Ok(updated) = super::diff::changed(payload, current) else { return Ok(Vec::new()); };
    if updated == *current { return Ok(Vec::new()); }
    Ok(vec![ChangeStock { id: payload.id.clone(), edit: payload.edit.inverse() }.into()])
}
