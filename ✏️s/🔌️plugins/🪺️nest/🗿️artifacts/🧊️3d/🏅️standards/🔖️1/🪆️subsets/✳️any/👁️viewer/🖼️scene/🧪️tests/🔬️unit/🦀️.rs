//! 🧪️ The scene against the language-neutral fixture its Python oracle checks.

use super::*;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("scene fixture")
}

fn decode<T: semio_framework_value::FromValue>(value: &serde_json::Value) -> T {
    semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture value decodes")
}

fn close(a: V3, b: V3) -> bool {
    (0..3).all(|i| (a[i] - b[i]).abs() < 1e-6)
}

#[test]
fn posed_bounds_match_the_fixture() {
    for case in fixture()["bounds"].as_array().unwrap() {
        let size: Vec<f64> = decode(&case["size"]);
        let (min, max) = posed_bounds(([0.0; 3], [size[0], size[1], size[2]]), &decode(&case["pose"]), [0.0; 3]);
        let (want_min, want_max): (Vec<f64>, Vec<f64>) = (decode(&case["min"]), decode(&case["max"]));
        assert!(close(min, [want_min[0], want_min[1], want_min[2]]) && close(max, [want_max[0], want_max[1], want_max[2]]), "{}: {min:?} {max:?}", case["id"]);
    }
}

#[test]
fn container_copies_stand_side_by_side_and_unplaced_copies_wait() {
    let fixture = fixture();
    let document: Nest3dSnapshot = decode(&fixture["document"]);
    let found: Vec<(String, u32, f64)> = bins(&document).into_iter().map(|bin| (bin.container_id, bin.copy, bin.min[0])).collect();
    let wanted: Vec<(String, u32, f64)> = fixture["bins"].as_array().unwrap().iter().map(|bin| (bin["containerId"].as_str().unwrap().into(), bin["copy"].as_u64().unwrap() as u32, bin["x"].as_f64().unwrap())).collect();
    assert_eq!(found, wanted);
    let waiting: Vec<String> = bodies(&document, &document.placements).into_iter().filter(|body| body.staged).map(|body| body.id).collect();
    assert_eq!(waiting, decode::<Vec<String>>(&fixture["unplaced"]));
    assert!(bodies(&document, &document.placements).iter().filter(|body| body.staged).all(|body| body.max[1] < 0.0), "the staging row lies in front of the containers");
}

#[test]
fn a_pinned_copy_is_marked_without_colour() {
    let document: Nest3dSnapshot = decode(&fixture()["document"]);
    let marks = paint::Marks::default();
    let annotations = paint::annotations(&paint::visible(&document, &marks), &marks, &Default::default());
    let semio_plugin::World3dAnnotation::Marker(pin) = &annotations[0] else { panic!("expected a marker") };
    assert!(pin.text.en.starts_with("[P] a#0") && pin.text.de.ends_with("fixiert"));
    assert_eq!(pin.shape, semio_plugin::World3dMarkerShape::Cross);
}
