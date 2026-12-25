use super::*;

fn drawing() -> DwgSnapshot {
    let bytes = include_bytes!("../../../../../../../🖼️assets/🏛️architectural/🏛️architectural.dwg");
    semio_s_artifact_stdio_dwg_read::standards::v_ac1024::subsets::any::io::import::decode_dwg(bytes).expect("a real AC1024 file opens")
}

#[test]
fn the_viewer_paints_the_drawing_and_the_selection_on_the_overlay_lane() {
    let snapshot = drawing();
    let scene = canvas::scene(&snapshot, 0);
    let handle = scene.items().iter().map(|item| item.handle).find(|handle| *handle != 0).expect("the fixture draws entities");
    let plain = scene_payload(&snapshot, 0, &[], &[], &[]);
    let selected = scene_payload(&snapshot, 0, &[handle], &[], &[]);
    assert!(plain.layers_json.contains("\"segments\""));
    assert_eq!(plain.overlay_layers_json.as_deref(), Some("[]"));
    assert!(selected.overlay_layers_json.unwrap().contains("accent"));
    let layers: std::collections::BTreeSet<u64> = scene.items().iter().map(|item| item.layer_handle).collect();
    let hidden = scene_payload(&snapshot, 0, &[], &layers.into_iter().collect::<Vec<_>>(), &[]);
    assert!(hidden.layers_json.len() < plain.layers_json.len());
}

#[test]
fn measuring_two_objects_reports_their_distance_in_both_languages() {
    let snapshot = drawing();
    let handles: Vec<u64> = canvas::scene(&snapshot, 0).items().iter().map(|item| item.handle).filter(|handle| *handle != 0).take(2).collect();
    assert!(measures(&snapshot, 0, &handles, Locale::En).iter().any(|line| line.starts_with("Distance")));
    assert!(measures(&snapshot, 0, &handles, Locale::De).iter().any(|line| line.starts_with("Abstand")));
}
