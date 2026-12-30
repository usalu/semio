//! 🖱️ The document and the signature windows of the shared selection law, read by the editor and the viewer.

use semio_s_artifact_norm_din16798_model::Din16798Snapshot;
use semio_s_plugin_norm_app_surface::selection_law::SelectionCases;

pub fn cases() -> SelectionCases<Din16798Snapshot> {
    let mut document = Din16798Snapshot::default();
    let mut room = document.zones[0].clone();
    let ids = [room.id.clone(), "second-room".to_owned()];
    (room.id, room.name) = (ids[1].clone(), "Second room".to_owned());
    document.zones.push(room);
    let windows = [super::COMFORT_CHART, super::VENTILATION].into_iter().map(|role| (role, "zones", ids.clone())).collect();
    SelectionCases { document, windows }
}
