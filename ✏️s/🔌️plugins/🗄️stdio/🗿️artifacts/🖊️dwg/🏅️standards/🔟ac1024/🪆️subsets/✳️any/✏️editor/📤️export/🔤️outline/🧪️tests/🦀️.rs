use super::*;

/// 🔮️ ttf-parser measures the same advances from the same face.
#[test]
fn advances_agree_with_ttf_parser() {
    let source = FONT_SOURCES.iter().find(|source| source.family == "Share Tech Mono").expect("the canvas face");
    let face = ttf_parser::Face::parse(source.bytes.0, 0).expect("parses");
    let text = "Semio 1:50";
    let expected: f64 = text.chars().map(|character| f64::from(face.glyph_hor_advance(face.glyph_index(character).expect("covered")).expect("advance")) / f64::from(face.units_per_em())).sum();
    let line = shape(text).expect("shapes");
    assert!((line.advance - expected).abs() < 1e-9, "{} {expected}", line.advance);
}

#[test]
fn every_character_of_a_bundled_face_has_an_outline() {
    for text in ["ÄÖÜäöüß", "Ελληνικά", "Привет", "⌀±°×", "𝔸𝑥", "😀🏗"] {
        let line = shape(text).expect("shapes");
        assert!(!line.missing && !line.segments.is_empty(), "{text}");
    }
    assert!(shape("漢").expect("shapes").missing);
}
