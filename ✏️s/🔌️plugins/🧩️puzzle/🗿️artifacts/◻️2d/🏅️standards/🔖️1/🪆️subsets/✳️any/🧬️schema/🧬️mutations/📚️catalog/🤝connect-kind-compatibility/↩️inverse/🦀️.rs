//! ↩️ Removes a newly inserted compatibility pair.

use crate::Puzzle2dSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::disconnect_kind_compatibility::{DisconnectKindCompatibility, disconnect_kind_compatibility};

pub fn inverse<Op: From<DisconnectKindCompatibility>>(payload: &super::ConnectKindCompatibility, base: &Puzzle2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    if payload.ownership_error().is_some() {
        return Ok(Vec::new());
    }
    if base.meta.kind_compatibility.iter().any(|row| row.identity() == payload.identity()) {
        return Ok(Vec::new());
    }
    Ok(vec![disconnect_kind_compatibility(&payload.record())])
}
