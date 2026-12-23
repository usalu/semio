use super::*;
use semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphSnapshot;
use crate::standards::v1::subsets::any::schema::test_support::fixture_rule;

#[test]
fn unfinished_text_keeps_the_last_readable_preview() {
    let rule = fixture_rule();
    let mut draft = Draft::of(ExpressionTarget::Condition);
    assert_eq!(draft.shown(&rule), "a.name = 'b'");
    draft.type_text("a.name = 'c'".into());
    draft.type_text("a.name = 'c' and".into());
    assert_eq!(draft.shown(&rule), "a.name = 'c' and");
    assert_eq!(draft.preview_rule(&rule).condition.as_deref(), Some("a.name = 'c'"));
    assert!(error_span(draft.shown(&rule)).is_some());
}

#[test]
fn the_mark_sits_on_the_unreadable_part() {
    let text = "a.name = = 1";
    let (start, _) = error_span(text).unwrap();
    assert_eq!(start, 9);
    assert!(marked(text).unwrap().starts_with("a.name = ⟦="));
    assert!(tokens_json(text).contains("\"class\":\"property\""));
    assert_eq!(marked("a.name = 1"), None);
    assert_eq!(error_span("  "), None);
}

#[test]
fn completion_offers_the_variables_and_their_properties() {
    let rule = fixture_rule();
    let scope = scope(&rule, &SemioGraphSnapshot::default());
    assert!(completions_json("a.", 2, &scope).contains("name"));
    assert!(completions_json("", 0, &scope).contains("\"a\""));
}
