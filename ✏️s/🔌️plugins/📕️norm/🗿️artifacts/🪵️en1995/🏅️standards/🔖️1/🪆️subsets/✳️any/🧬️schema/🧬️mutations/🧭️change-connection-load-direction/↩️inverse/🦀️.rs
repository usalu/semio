use crate::change_connection_load_direction::ChangeConnectionLoadDirection;

use semio_s_artifact_norm_en1995_model::En1995Snapshot;
pub fn inverse(payload: &ChangeConnectionLoadDirection, base: &En1995Snapshot) -> Option<crate::change_connection_load_direction::ChangeConnectionLoadDirection> {
    let Some(item) = base.connections.iter().find(|item| item.id == payload.connection_id) else { return None; };
    Some(ChangeConnectionLoadDirection { connection_id: payload.connection_id.clone(), new_value: item.load_direction })
}
