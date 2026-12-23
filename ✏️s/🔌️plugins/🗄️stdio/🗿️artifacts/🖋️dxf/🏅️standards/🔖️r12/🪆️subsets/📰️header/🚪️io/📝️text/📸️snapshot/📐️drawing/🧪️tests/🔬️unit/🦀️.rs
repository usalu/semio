//! 🔬️ The drawing of the fixture file, wherever its chunks are cut.

use super::*;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).expect("the fixture is JSON")
}

fn near(point: [f64; 2], expected: &serde_json::Value) -> bool {
    (point[0] - expected[0].as_f64().expect("x")).abs() < 1e-9 && (point[1] - expected[1].as_f64().expect("y")).abs() < 1e-9
}

#[test]
fn the_fixture_file_gives_the_expected_layers() {
    let fixture = fixture();
    let drawing = dxf_drawing(fixture["text"].as_str().expect("text").as_bytes()).expect("reads");
    assert_eq!(drawing.unit_metres, fixture["unitMetres"].as_f64());
    assert_eq!(drawing.segments as u64, fixture["segments"].as_u64().expect("segments"));
    assert_eq!(drawing.skipped.iter().map(|(kind, count)| (kind.clone(), *count as u64)).collect::<Vec<_>>(), fixture["skipped"].as_object().expect("skipped").iter().map(|(kind, count)| (kind.clone(), count.as_u64().expect("count"))).collect::<Vec<_>>());
    let layers = fixture["layers"].as_object().expect("layers");
    assert_eq!(drawing.layers.len(), layers.len());
    for (name, paths) in layers {
        let found = &drawing.layers[name];
        assert_eq!(found.len(), paths.as_array().expect("paths").len(), "{name}");
        for (path, expected) in found.iter().zip(paths.as_array().expect("paths")) {
            assert_eq!(path.closed, expected["closed"] == true, "{name}");
            assert_eq!(path.points.len() as u64, expected["count"].as_u64().expect("count"), "{name}");
            assert!(near(path.points[0], &expected["first"]), "{name} {:?}", path.points[0]);
            assert!(near(*path.points.last().expect("last"), &expected["last"]), "{name}");
            if let Some(through) = expected.get("through") {
                assert!(path.points.iter().any(|point| near(*point, through)), "{name}");
            }
        }
    }
}

#[test]
fn every_chunk_boundary_gives_the_same_drawing() {
    let text = fixture()["text"].as_str().expect("text").as_bytes().to_vec();
    let whole = dxf_drawing(&text).expect("reads");
    for cut in 0..=text.len() {
        let mut cursor = DxfDrawingCursor::default();
        cursor.push(&text[..cut]).expect("head");
        cursor.push(&text[cut..]).expect("tail");
        assert_eq!(cursor.finish().expect("reads"), whole, "cut at {cut}");
    }
}

#[test]
fn closed_and_binary_formats_are_refused() {
    assert!(dxf_drawing(b"AC1032\0\0\0\n").expect_err("dwg").contains("DWG"));
    assert!(dxf_drawing(b"AutoCAD Binary DXF\r\n").expect_err("binary").contains("ASCII"));
}
