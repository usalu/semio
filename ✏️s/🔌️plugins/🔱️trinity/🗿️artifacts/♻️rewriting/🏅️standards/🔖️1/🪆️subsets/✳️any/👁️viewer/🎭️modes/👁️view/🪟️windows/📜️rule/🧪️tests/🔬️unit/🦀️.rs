use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
#[allow(unused_imports)]
use semio_plugin::WindowKindDefinition;
#[allow(unused_imports)]
use semio_plugin::app::{TextView, TextWindowKit, WindowKit};
use crate::viewer::rewriting::modes::view::windows::rule::*;

#[semio_framework_async_macros::async_test]
async fn definition_declares_the_shared_text_window_kind() {
    let def = definition();
    assert_eq!(def.id, WINDOW_KIND_ID);
}

#[semio_framework_async_macros::async_test]
async fn the_text_window_renders_the_rule_in_both_languages() {
    let state = RewritingSnapshot { rule: crate::standards::v1::subsets::any::schema::test_support::fixture_rule(), ..Default::default() };
    for locale in [semio_plugin::Locale::En, semio_plugin::Locale::De] {
        assert!(render(&state, locale).is_ok());
    }
    assert!(semio_s_artifact_trinity_rewriting_inferences::rule_text(&state.rule).starts_with("MATCH (a:Piece)"));
}
