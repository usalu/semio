//! 🧪️ Example round trip — the PRINTED document parses back to the committed authority.

#[test]
fn printed_text_parses_back_to_the_authored_document() {
    let document = crate::examples::sweatshirt_marker::document();
    let text = pack::snapshot::ArtifactDsl::print_dsl(&document);
    let parsed: crate::Nest2dSnapshot = <crate::Nest2dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&text).expect("the printed example parses");
    assert_eq!(parsed, document, "the printed text is not the document it was printed from");
}

#[test]
fn the_example_source_carries_the_printed_document() {
    let source = crate::examples::sweatshirt_marker::source();
    assert_eq!(source.id(), crate::examples::sweatshirt_marker::ID);
    assert!(source.document_json().len() > 8, "the example payload must not be empty");
}
