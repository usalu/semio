use super::*;

#[test]
fn the_refusal_text_names_the_artifact_kind() {
    assert!(REFUSAL_TEXT.contains(crate::KIND));
}
