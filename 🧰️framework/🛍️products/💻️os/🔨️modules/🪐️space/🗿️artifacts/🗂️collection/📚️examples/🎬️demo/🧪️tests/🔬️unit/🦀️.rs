use super::*;

#[test]
fn the_demo_text_is_the_printed_collection_document() {
    assert!(COLLECTION_DEMO_TEXT.starts_with("schema=s.collection"));
}
