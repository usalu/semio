//! 🧵️ Offset handle position and drag on the shared closed path.
use super::*;

#[test]
fn start_offset_handle_follows_the_shared_drags() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let point = |value: &serde_json::Value| [value[0].as_f64().unwrap(), value[1].as_f64().unwrap()];
    let mut segments = vec![PathSegment::Move { to: point(&law["polygon"][0]) }];
    segments.extend(law["polygon"].as_array().unwrap().iter().skip(1).map(|corner| PathSegment::Line { to: point(corner) }));
    let line = measure_path(&segments, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);
    for row in law["drags"].as_array().unwrap() {
        let path = DrawingTextPath { layer_id: "path".into(), start_offset: row["startOffset"].as_f64().unwrap(), side: DrawingTextPathSide::parse(row["side"].as_str().unwrap()).unwrap() };
        let handle = offset_point(&line, &path).unwrap();
        let expected = point(&row["handle"]);
        assert!((handle[0] - expected[0]).abs() < 1e-9 && (handle[1] - expected[1]).abs() < 1e-9, "{}: {handle:?}", row["name"]);
        let dragged = drag_offset(&line, &path, handle, point(&row["cursor"])).unwrap();
        assert!((dragged.start_offset - row["expected"].as_f64().unwrap()).abs() < 1e-9, "{}: {}", row["name"], dragged.start_offset);
    }
    for row in law["bounds"].as_array().unwrap() {
        let path = DrawingTextPath { layer_id: "path".into(), start_offset: row["startOffset"].as_f64().unwrap(), side: DrawingTextPathSide::parse(row["side"].as_str().unwrap()).unwrap() };
        let dragged = drag_offset(&line, &path, point(&row["from"]), point(&row["cursor"])).unwrap();
        assert_eq!(dragged.start_offset, row["expected"].as_f64().unwrap(), "{}", row["name"]);
    }
}
