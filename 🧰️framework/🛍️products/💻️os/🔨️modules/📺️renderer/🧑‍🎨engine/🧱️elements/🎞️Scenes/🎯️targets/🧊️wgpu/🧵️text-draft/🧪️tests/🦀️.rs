//! 🧪️ The draft layout against the fixture the TypeScript twin reads.
use super::layout;
use semio_ui_scene_plane::{TextOverlay, TextOverlayActions, TextOverlayAlign, TextOverlayEscape, TextOverlayStyle};
use serde_json::Value;

const FIXTURE: &str = include_str!("🧫️fixtures/🔣️.json");

fn overlay(fixture: &Value, id: &str, align: TextOverlayAlign, width: Option<f64>) -> TextOverlay {
    TextOverlay {
        id: id.into(),
        value: String::new(),
        transform: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
        width,
        style: TextOverlayStyle { font_family: "Noto Sans".into(), font_size: fixture["fontSize"].as_f64().unwrap(), line_height: fixture["lineHeight"].as_f64().unwrap(), letter_spacing: 0.0, color: [0.0, 0.0, 0.0, 1.0], align, italic: false, bold: false },
        label: "Text".into(),
        escape: TextOverlayEscape::Cancel,
        closing: false,
        live: false,
        revision: 0,
        lines: Vec::new(),
        limit: None,
        actions: TextOverlayActions { input: String::new(), commit: "commitTextEdit".into(), cancel: "cancelTextEdit".into(), chords: Vec::new() },
    }
}

#[test]
fn draft_lines_match_the_fixture() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    let step = fixture["advance"].as_f64().unwrap();
    for case in fixture["layouts"].as_array().unwrap() {
        let align = match case["align"].as_str().unwrap() {
            "center" => TextOverlayAlign::Center,
            "end" => TextOverlayAlign::End,
            _ => TextOverlayAlign::Start,
        };
        let value = case["value"].as_str().unwrap();
        let lines = layout(value, &overlay(&fixture, "layout", align, case["width"].as_f64()), &mut |_, _| step);
        let expected = case["lines"].as_array().unwrap();
        assert_eq!(lines.len(), expected.len(), "{value:?}");
        for (laid, expected) in lines.iter().zip(expected) {
            assert_eq!(&value[laid.bytes.clone()], expected["text"].as_str().unwrap());
            assert_eq!(laid.line.top, expected["top"].as_f64().unwrap());
            let stops: Vec<(u64, f64)> = laid.line.stops.iter().map(|stop| (u64::from(stop.offset), stop.x)).collect();
            let wanted: Vec<(u64, f64)> = expected["stops"].as_array().unwrap().iter().map(|stop| (stop[0].as_u64().unwrap(), stop[1].as_f64().unwrap())).collect();
            assert_eq!(stops, wanted, "{value:?}");
        }
    }
}
