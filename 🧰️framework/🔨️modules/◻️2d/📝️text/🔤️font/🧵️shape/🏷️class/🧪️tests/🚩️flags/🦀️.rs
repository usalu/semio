//! 🏷️ Every lookup flag passes over exactly the glyphs the font's own tables say.
use super::*;
use semio_framework_2d_text_font::{FontFaceAdmissionJob, FontOutlineLimits, StaticFontBytes};
use semio_framework_2d_text_font_testing::{close, with_work};

static SERIF: &[u8] = include_bytes!("../../../../../../../📚️compiler/🌍️world/🔤️fonts/📖️LibertinusSerif-Regular.otf");

fn classify(bytes: &'static [u8], glyph: u16, flags: u16, set: u16) -> Result<(u16, bool), &'static str> {
    let mut admission = FontFaceAdmissionJob::new(StaticFontBytes(bytes), FontOutlineLimits::default());
    while !with_work(4096, |work, _| admission.advance(4096, work)).unwrap().done {}
    let face = admission.result().unwrap();
    let mut cursor = FontGlyphClassCursor::filtered(face, glyph, flags, set)?;
    let result = (0..100_000).find_map(|_| match with_work(1, |work, effect| cursor.step(bytes, work, effect)) { Ok(true) => Some(Ok(())), Ok(false) => None, Err(error) => Some(Err(error)) }).expect("classification ends");
    close(admission);
    result.and_then(|()| Ok((cursor.result()?, cursor.skipped())))
}

#[test]
fn lookup_flags_pass_over_the_glyphs_the_glyph_definition_states() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let number = |row: &serde_json::Value, key: &str| row[key].as_u64().unwrap() as u16;
    for row in law["cases"].as_array().unwrap() {
        assert_eq!(classify(SERIF, number(row, "glyph"), number(row, "flags"), number(row, "set")), Ok((number(row, "class"), row["skipped"].as_bool().unwrap())), "{row}");
    }
    for row in law["refused"].as_array().unwrap().iter().filter(|row| row["minor"].is_null()) {
        assert_eq!(classify(SERIF, number(row, "glyph"), number(row, "flags"), number(row, "set")).err(), row["reason"].as_str(), "{row}");
    }
}
