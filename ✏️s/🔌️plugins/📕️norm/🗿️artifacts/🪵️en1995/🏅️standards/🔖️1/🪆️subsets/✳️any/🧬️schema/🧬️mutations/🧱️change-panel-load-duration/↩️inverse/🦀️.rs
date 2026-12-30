use crate::change_panel_load_duration::ChangePanelLoadDuration;

use semio_s_artifact_norm_en1995_model::En1995Snapshot;
pub fn inverse(payload: &ChangePanelLoadDuration, base: &En1995Snapshot) -> Option<crate::change_panel_load_duration::ChangePanelLoadDuration> {
    match base.panels.iter().find(|item| item.id == payload.panel_id) {
        Some(item) => Some(ChangePanelLoadDuration { panel_id: payload.panel_id.clone(), new_value: item.load_duration }),
        None => None,
    }
}
