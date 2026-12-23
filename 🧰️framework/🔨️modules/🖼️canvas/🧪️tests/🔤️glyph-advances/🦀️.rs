//! 🔤️ The glyph advance table measures the fixture cases, and its advances are the ones of the face itself as a third-party font reader sees them.

use semio_framework_canvas_scene::text::{label_table_line_height, label_table_width, GLYPH_ADVANCE_TABLE};
use serde_json::Value;

const CASES: &str = include_str!("../../🧫️fixtures/🔤️glyph-advances/🔣️.json");
const FACE: &[u8] = include_bytes!("../../🖼️assets/🔤️MapLabelSans.ttf");

#[test]
fn table_widths_match_the_fixture_cases() {
    let fixture: Value = serde_json::from_str(CASES).expect("fixture");
    let cases = fixture["cases"].as_array().expect("cases");
    assert!(cases.len() >= 40);
    for case in cases {
        let text = case["text"].as_str().expect("text");
        let px = case["px"].as_f64().expect("px");
        let expected = case["width"].as_f64().expect("width");
        assert!((label_table_width(text, px) - expected).abs() < 1e-9, "{text:?} at {px}: {} != {expected}", label_table_width(text, px));
    }
    assert!(label_table_line_height() >= 1.0);
}

#[test]
fn table_advances_match_the_face_read_by_ttf_parser() {
    let face = ttf_parser::Face::parse(FACE, 0).expect("face");
    let table: Value = serde_json::from_str(GLYPH_ADVANCE_TABLE).expect("table");
    assert_eq!(table["unitsPerEm"].as_u64(), Some(u64::from(face.units_per_em())));
    let glyphs = table["glyphs"].as_object().expect("glyphs");
    for (code, advance) in glyphs {
        let character = char::from_u32(code.parse().expect("code point")).expect("scalar value");
        let glyph = face.glyph_index(character).unwrap_or_else(|| panic!("face lacks {character:?}"));
        assert_eq!(advance.as_u64(), face.glyph_hor_advance(glyph).map(u64::from), "{character:?}");
    }
    let mapped = (0..=0xFFFFu32).filter_map(char::from_u32).filter(|character| !character.is_control() && face.glyph_index(*character).is_some()).count();
    assert!(glyphs.len() >= mapped, "table has {} of {mapped} glyphs", glyphs.len());
}
