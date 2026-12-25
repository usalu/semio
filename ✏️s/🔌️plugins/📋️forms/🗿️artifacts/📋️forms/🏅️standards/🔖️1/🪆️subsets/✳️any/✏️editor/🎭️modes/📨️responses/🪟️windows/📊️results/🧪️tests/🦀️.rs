use crate::editor::forms::modes::responses::results::transient::FormsResultsWindowTransient;
use crate::editor::forms::modes::responses::results::*;
use crate::editor::forms::terminology::forms_play_labels;
use crate::schema::response::{FormsAnswer, FormsResponse};
use crate::FormsSnapshot;
use semio_framework_test_fixtures::fixture_text;
use semio_plugin::{ViewModel, ViewWindowInstance};
use semio_ui_locale::{Locale, Terminology};

fn responses(count: usize, answers: usize) -> FormsSnapshot {
    let mut snapshot = FormsSnapshot::default();
    snapshot.responses = (0..count).map(|index| FormsResponse {
        id: format!("response-{index}"), submitted_at: 1_790_545_740_000 + index as u64, definition_version: "revision-a".into(),
        answers: (0..answers).map(|answer| FormsAnswer { question_id: format!("q-{answer}"), label: format!("Question {answer}"), kind: "text".into(), value: semio_framework_value::DslValue::String(format!("Answer {index}")) }).collect(),
    }).collect();
    snapshot
}

fn view(locale: Locale) -> ViewModel {
    ViewModel { window_id: Some("results".into()), window_instances: vec![ViewWindowInstance { id: "results".into(), window_kind_id: WINDOW.into() }], tree_viewport_rows: Some(8), ..ViewModel::new(locale, Terminology::Native) }
}

fn rendered(snapshot: &FormsSnapshot, state: &FormsResultsWindowTransient, locale: Locale) -> String {
    let view = view(locale);
    let node = render(snapshot, state, forms_play_labels(&view), &view).unwrap();
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap()
}

fn shown(view: &str) -> FormsResultsWindowTransient {
    FormsResultsWindowTransient { view: view.into(), ..Default::default() }
}

#[test]
fn shared_change_cases_move_the_window_state() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("🧫️fixtures/🔣️.json")).unwrap();
    let snapshot = responses(fixture["responses"].as_u64().unwrap() as usize, 1);
    for case in fixture["changes"].as_array().unwrap() {
        let next = change(&snapshot, FormsResultsWindowTransient::default(), case["field"].as_str(), case["value"].as_str(), case["id"].as_str(), Locale::En);
        let actual: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&next)).unwrap();
        for (member, expected) in case["expect"].as_object().unwrap() { assert_eq!(&actual[member], expected, "{} {member}", case["field"]); }
    }
}

#[test]
fn three_views_show_answers_dates_and_actions_without_raw_json() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let snapshot = responses(3, 2);
    let summary = rendered(&snapshot, &shown("summary"), Locale::En);
    assert!(summary.contains("Answer 2") && summary.contains("exportResponses") && summary.contains("showResponses"));
    assert!(summary.contains("exportTable") && summary.contains("importTableRequest"));
    let table = rendered(&snapshot, &shown("table"), Locale::De);
    assert!(table.contains("response-2") && table.contains("27.09.2026") && table.contains("discardResponse"));
    let single = rendered(&snapshot, &shown("single"), Locale::En);
    assert!(single.contains("Question 0") && single.contains("2026-09-27") && single.contains("can be undone"));
    for tree in [summary, table, single] { assert!(!tree.contains("questionId")); }
}

#[test]
fn large_sets_wait_for_statistics_and_keep_them_while_unchanged() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let snapshot = responses(10_000, 3);
    let state = shown("summary");
    assert!(!fits_inline(&snapshot) && needs_report(&snapshot, &state, Locale::En));
    assert!(rendered(&snapshot, &state, Locale::En).contains("Calculate Statistics"));
    assert!(!needs_report(&snapshot, &shown("table"), Locale::En));
    let windowed = rendered(&snapshot, &shown("table"), Locale::En);
    assert!(windowed.contains("response-9999") && !windowed.contains("response-5000"));
    let labels = forms_play_labels(&view(Locale::En));
    let words = report_words(labels, Locale::En);
    let mut builder = crate::schema::response::report::ReportBuilder::new(&snapshot.definition, query_of(&state), &words);
    let mut turns = 0;
    while !builder.advance(&snapshot.responses, &words, 250) { turns += 1; assert_eq!(builder.done(), turns * 250); }
    let kept = keep(&snapshot, state, &builder.finish(), Locale::En);
    assert!(!needs_report(&snapshot, &kept, Locale::En) && needs_report(&snapshot, &kept, Locale::De));
}

#[test]
fn a_long_answer_stays_readable_and_read_only() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../🧪️tests/🧫️fixtures/📝️answer.json")).unwrap();
    let recipe = &fixture["answer"];
    let answer = recipe["unit"].as_str().unwrap().repeat(recipe["repeat"].as_u64().unwrap() as usize);
    let mut snapshot = responses(1, 1);
    snapshot.responses[0].answers[0].value = semio_framework_value::DslValue::String(answer);
    let tree = rendered(&snapshot, &shown("single"), Locale::En);
    assert!(tree.contains("framework.scene.text.buffer") && !tree.contains("setTryValue"));
}

#[test]
fn kept_statistics_hold_positions_at_a_fixed_width_apart_from_the_summaries() {
    let snapshot = responses(10_000, 3);
    let state = shown("summary");
    let words = report_words(forms_play_labels(&view(Locale::En)), Locale::En);
    let kept = keep(&snapshot, state.clone(), &crate::schema::response::report::report(&snapshot.definition, &snapshot.responses, query_of(&state), &words), Locale::En);
    assert_eq!(kept.matched.len(), 10_000 * 8);
    assert!(kept.report.contains("\"matched\":[]"), "a render parses the summaries without any position");
}

#[test]
fn an_extension_answer_reads_as_name_and_value_pairs() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut snapshot = responses(1, 1);
    snapshot.responses[0].answers[0].kind = "flow".into();
    snapshot.responses[0].answers[0].value = semio_framework_value::DslValue::Object(vec![("quantity".into(), semio_framework_value::DslValue::Number(semio_framework_value::Number::UInt(2)))]);
    for view in ["table", "single"] {
        let tree = rendered(&snapshot, &shown(view), Locale::En);
        assert!(tree.contains("quantity: 2") && !tree.contains("{\\\"quantity"), "{view}");
    }
}

#[test]
fn positions_kept_for_a_large_set_do_not_leak_into_a_smaller_one() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let state = FormsResultsWindowTransient { view: "table".into(), search: "nobody".into(), matched: "00000000".into(), ..Default::default() };
    let tree = rendered(&responses(3, 1), &state, Locale::En);
    assert!(tree.contains("No response matches") && !tree.contains("response-0"));
}

#[test]
fn every_answer_kind_reads_as_text_and_the_summary_charts_it() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("🧫️fixtures/🔣️answers.json")).unwrap();
    let mut snapshot = FormsSnapshot::default();
    snapshot.definition = semio_framework_pack_json::from_json_str(&fixture["definition"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    snapshot.responses = vec![semio_framework_pack_json::from_json_str(&fixture["response"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()];
    let trees = rendered(&snapshot, &shown("summary"), Locale::En) + &rendered(&snapshot, &FormsResultsWindowTransient { view: "single".into(), ..Default::default() }, Locale::En);
    for expected in fixture["readable"].as_array().unwrap().iter().chain(fixture["summary"].as_array().unwrap()) {
        assert!(trees.contains(expected.as_str().unwrap()), "{expected}");
    }
    for raw in fixture["raw"].as_array().unwrap() {
        assert!(!trees.contains(raw.as_str().unwrap()), "{raw}");
    }
}

#[test]
fn results_and_the_review_page_name_a_signed_answer_alike() {
    for (locale, german) in [(semio_ui_locale::Locale::En, false), (semio_ui_locale::Locale::De, true)] {
        let view = ViewModel::new(locale, semio_ui_locale::Terminology::Native);
        assert_eq!(forms_play_labels(&view).signature.as_str(), crate::answering::words(german).signature);
    }
}
