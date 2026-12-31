//! ↩️ A guarded reverse deletion of one created kind.

use crate::mutations::delete_part::DeletePart;
use crate::schema::snapshot::{Nest2dRefusal, Nest2dSnapshot};

pub(super) fn leaf(payload: &super::CreatePart, _: &Nest2dSnapshot) -> Result<DeletePart, Nest2dRefusal> {
    Ok(DeletePart { id: payload.part.id.clone(), expected: Some(payload.part.clone()), expected_placements: Some(payload.placements.clone()), expected_reservations: Some(payload.reservations.clone()) })
}
