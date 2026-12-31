//! ↩️ A guarded reverse deletion of one created kind.

use crate::mutations::delete_stock::DeleteStock;
use crate::schema::snapshot::{Nest2dRefusal, Nest2dSnapshot};

pub(super) fn leaf(payload: &super::CreateStock, _: &Nest2dSnapshot) -> Result<DeleteStock, Nest2dRefusal> {
    Ok(DeleteStock { id: payload.stock.id.clone(), expected: Some(payload.stock.clone()), expected_placements: Some(payload.placements.clone()) })
}
