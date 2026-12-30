//! 🖱️ The document and the signature windows of the shared selection law, read by the editor and the viewer.

use semio_s_artifact_norm_din4108_model::Din4108Snapshot;
use semio_s_plugin_norm_app_surface::selection_law::SelectionCases;

pub fn cases() -> SelectionCases<Din4108Snapshot> {
    let mut document = Din4108Snapshot::default();
    let (mut element, mut zone) = (document.elements[0].clone(), document.zones[0].clone());
    let (elements, zones) = ([element.id.clone(), "second-element".to_owned()], [zone.id.clone(), "second-zone".to_owned()]);
    (element.id, zone.id) = (elements[1].clone(), zones[1].clone());
    document.elements.push(element);
    document.zones.push(zone);
    let windows = vec![(super::LAYER_STACK, "elements", elements.clone()), (super::MOISTURE, "elements", elements), (super::SOLAR_INPUT, "zones", zones)];
    SelectionCases { document, windows }
}
