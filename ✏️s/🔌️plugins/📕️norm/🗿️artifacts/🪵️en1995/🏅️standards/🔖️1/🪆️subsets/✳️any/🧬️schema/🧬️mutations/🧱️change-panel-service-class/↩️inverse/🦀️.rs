use crate::change_panel_service_class::ChangePanelServiceClass;

use semio_s_artifact_norm_en1995_model::En1995Snapshot;
pub fn inverse(payload: &ChangePanelServiceClass, base: &En1995Snapshot) -> Option<crate::change_panel_service_class::ChangePanelServiceClass> {
    match base.panels.iter().find(|item| item.id == payload.panel_id) {
        Some(item) => Some(ChangePanelServiceClass { panel_id: payload.panel_id.clone(), new_value: item.service_class }),
        None => None,
    }
}
