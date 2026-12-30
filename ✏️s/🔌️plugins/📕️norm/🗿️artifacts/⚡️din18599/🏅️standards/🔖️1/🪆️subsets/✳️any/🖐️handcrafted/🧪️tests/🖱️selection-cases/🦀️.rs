//! 🖱️ The document and the signature windows of the shared selection law, read by the editor and the viewer.

use semio_s_artifact_norm_din18599_model::Din18599Snapshot;
use semio_s_plugin_norm_app_surface::selection_law::SelectionCases;

pub fn cases() -> SelectionCases<Din18599Snapshot> {
    let mut document = Din18599Snapshot::default();
    let mut zone = document.zones[0].clone();
    let ids = [zone.id.clone(), "second-zone".to_owned()];
    zone.id = ids[1].clone();
    document.zones.push(zone);
    SelectionCases { document, windows: vec![(super::ZONE_TREE, "zones", ids)] }
}
