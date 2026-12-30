use crate::change_connection_action_category::ChangeConnectionActionCategory;

use semio_s_artifact_norm_en1995_model::En1995Snapshot;
pub fn inverse(payload: &ChangeConnectionActionCategory, base: &En1995Snapshot) -> Option<crate::change_connection_action_category::ChangeConnectionActionCategory> {
    let Some(item) = base.connections.iter().find(|item| item.id == payload.connection_id).and_then(|item| item.actions.iter().find(|action| action.id == payload.action_id)) else { return None; };
    Some(ChangeConnectionActionCategory { connection_id: payload.connection_id.clone(), action_id: payload.action_id.clone(), new_value: item.category })
}
