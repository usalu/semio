//! ↩️ `change-conn-welds-direction` inverse: restores the previous `welds.direction`.

use crate::change_conn_welds_direction::ChangeConnWeldsDirection;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

pub fn inverse<Op>(payload: &ChangeConnWeldsDirection, base: &En1999Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_conn_welds_direction::ChangeConnWeldsDirection> {
    Ok(match base.connections.iter().find(|row| row.id == payload.connection_id) {
        Some(row) => vec![Op::from(ChangeConnWeldsDirection { connection_id: payload.connection_id.clone(), new_welds_direction: row.welds.direction })],
        None => Vec::new(),
    })
}
