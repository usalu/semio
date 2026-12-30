use crate::change_connection_load_angle::ChangeConnectionLoadAngle;

use semio_s_artifact_norm_en1995_model::En1995Snapshot;
pub fn inverse(payload: &ChangeConnectionLoadAngle, base: &En1995Snapshot) -> Option<crate::change_connection_load_angle::ChangeConnectionLoadAngle> {
    let Some(item) = base.connections.iter().find(|item| item.id == payload.connection_id) else { return None; };
    Some(ChangeConnectionLoadAngle { connection_id: payload.connection_id.clone(), new_value: item.load_angle_rad })
}
