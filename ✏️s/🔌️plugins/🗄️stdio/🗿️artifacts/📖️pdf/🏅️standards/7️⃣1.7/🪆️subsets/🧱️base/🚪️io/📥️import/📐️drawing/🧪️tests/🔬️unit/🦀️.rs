//! 🔬️ The drawing of the fixture pages, against the values pypdf's reading of the same content gives.

use super::*;
use crate::standards::v1_7::subsets::base::io::import::decode_pdf;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).expect("the fixture is JSON")
}

fn near(point: [f64; 2], expected: &serde_json::Value) -> bool {
    (point[0] - expected[0].as_f64().expect("x")).abs() < 1e-3 && (point[1] - expected[1].as_f64().expect("y")).abs() < 1e-3
}

#[test]
fn the_fixture_pages_give_the_expected_layers() {
    for case in fixture()["cases"].as_array().expect("cases") {
        let snapshot = decode_pdf(case["pdf"].as_str().expect("pdf").as_bytes()).expect("reads");
        let drawing = pdf_drawing(&snapshot, 0).expect("has lines");
        assert_eq!(drawing.segments as u64, case["segments"].as_u64().expect("segments"), "rotate {}", case["rotate"]);
        let layers = case["layers"].as_object().expect("layers");
        assert_eq!(drawing.layers.len(), layers.len());
        for (name, paths) in layers {
            let found = &drawing.layers[name];
            assert_eq!(found.len(), paths.as_array().expect("paths").len(), "{name}");
            for (path, expected) in found.iter().zip(paths.as_array().expect("paths")) {
                assert_eq!(path.closed, expected["closed"] == true, "{name}");
                assert_eq!(path.points.len() as u64, expected["count"].as_u64().expect("count"), "{name}");
                assert!(near(path.points[0], &expected["first"]), "{name} {:?}", path.points[0]);
                assert!(near(*path.points.last().expect("last"), &expected["last"]), "{name}");
            }
        }
    }
}

#[test]
fn a_scanned_page_and_a_missing_page_are_refused() {
    let snapshot = decode_pdf(fixture()["scanned"].as_str().expect("pdf").as_bytes()).expect("reads");
    assert!(pdf_drawing(&snapshot, 0).expect_err("no lines").contains("scanned"));
    assert!(pdf_drawing(&snapshot, 1).is_err());
}
