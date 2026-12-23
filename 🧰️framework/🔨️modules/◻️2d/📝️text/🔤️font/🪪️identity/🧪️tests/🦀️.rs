//! 🧪️ Font identity against ttf-parser on a shipped face, and the refusal of files that are no single SFNT font.
use super::*;

#[test]
fn identity_matches_ttf_parser() {
    let source = semio_framework_2d_text_font_testing::bytes("🚀️anta/🏛️latin/📖️regular");
    let identity = font_identity(&source).unwrap();
    let oracle = ttf_parser::Face::parse(&source, 0).unwrap();
    let family = [ttf_parser::name_id::TYPOGRAPHIC_FAMILY, ttf_parser::name_id::FAMILY]
        .into_iter()
        .find_map(|id| oracle.names().into_iter().filter(|name| name.name_id == id && name.is_unicode()).find_map(|name| name.to_string()))
        .unwrap();
    assert_eq!(identity.family, family);
    assert_eq!(identity.weight, oracle.weight().to_number());
    assert_eq!(identity.italic, oracle.is_italic());
    assert_eq!(identity.glyphs, oracle.number_of_glyphs());
    assert_eq!(identity.outlines, FontOutlines::TrueType);
}

#[test]
fn foreign_and_truncated_files_are_refused() {
    let source = semio_framework_2d_text_font_testing::bytes("🚀️anta/🏛️latin/📖️regular");
    assert_eq!(font_identity(&[]), Err("font.truncated"));
    assert_eq!(font_identity(b"wOF2\0\0\0\0\0\0\0\0"), Err("font.format"));
    assert_eq!(font_identity(b"ttcf\0\x01\0\0\0\0\0\x01"), Err("font.format"));
    assert!(font_identity(&source[..64]).is_err());
}
