use super::*;

#[test]
fn the_demo_text_is_the_printed_space_document() {
    assert!(SPACE_DEMO_TEXT.starts_with("schema=s.space"));
}
