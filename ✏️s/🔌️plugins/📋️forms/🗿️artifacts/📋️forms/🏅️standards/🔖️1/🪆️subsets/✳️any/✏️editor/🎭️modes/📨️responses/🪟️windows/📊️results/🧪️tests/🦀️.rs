use crate::editor::forms::modes::responses::results::transient::FormsResultsWindowTransient;
use crate::editor::forms::modes::responses::results::*;
use crate::editor::forms::terminology::forms_play_labels;
use crate::schema::response::{FormsAnswer, FormsResponse};
use crate::schema::response::report::ReportQuery;
use crate::FormsSnapshot;
use semio_framework_test_fixtures::fixture_text;
const _: &[u8] = include_bytes!("🧫️fixtures/🔣️.json");
const _: &[u8] = include_bytes!("🧫️fixtures/🔣️answers.json");
use semio_plugin::{ViewModel, ViewWindowInstance};
use semio_ui_locale::{Locale, Terminology};

const REVISION: [u8; 32] = [1; 32];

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
    rendered_at(snapshot, Some(&REVISION), state, locale)
}

fn rendered_at(snapshot: &FormsSnapshot, revision: Option<&[u8; 32]>, state: &FormsResultsWindowTransient, locale: Locale) -> String {
    let view = view(locale);
    let node = render(snapshot, revision, state, forms_play_labels(&view), &view).unwrap();
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap()
}

fn shown(view: &str) -> FormsResultsWindowTransient {
    FormsResultsWindowTransient { view: view.into(), ..Default::default() }
}

#[test]
fn shared_change_cases_move_the_window_state() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../✏️editor/🎭️modes/📨️responses/🪟️windows/📊️results/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let snapshot = responses(fixture["responses"].as_u64().unwrap() as usize, 1);
    for case in fixture["changes"].as_array().unwrap() {
        let next = change(&snapshot, &REVISION, FormsResultsWindowTransient::default(), case["field"].as_str(), case["value"].as_str(), case["id"].as_str(), Locale::En);
        let actual: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&next)).unwrap();
        for (member, expected) in case["expect"].as_object().unwrap() { assert_eq!(&actual[member], expected, "{} {member}", case["field"]); }
    }
}

#[test]
fn every_question_is_offered_for_sorting_on_one_page() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../✏️editor/🎭️modes/📨️responses/🪟️windows/📊️results/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["sortChoices"].as_array().unwrap() {
        let number = |key: &str| case[key].as_u64().unwrap() as usize;
        let (page, pages, offered) = sort_choices(number("total"), number("page"), case["selected"].as_u64().map(|at| at as usize));
        assert_eq!((page, pages), (number("expectPage"), number("pages")), "{case}");
        assert_eq!(offered, serde_json::from_value::<Vec<usize>>(case["offered"].clone()).unwrap(), "{case}");
    }
}

#[test]
fn the_sort_choice_pages_through_every_question() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let blocks: Vec<_> = (0..70).map(|at| serde_json::json!({ "id": format!("q-{at}"), "label": format!("Question {at}"), "kind": "text" })).collect();
    let mut snapshot = responses(2, 1);
    snapshot.definition = semio_framework_pack_json::from_json_str(&serde_json::json!({ "steps": [{ "id": "s", "title": "S", "blocks": blocks }] }).to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let last = rendered(&snapshot, &FormsResultsWindowTransient { sort_page: 2, ..shown("single") }, Locale::En);
    assert!(last.contains("Later Sort Questions") && last.contains("Question 69") && last.contains("q-60"));
    let few = rendered(&responses(2, 1), &shown("single"), Locale::En);
    assert!(!few.contains("Later Sort Questions"));
}

#[test]
fn responses_declare_a_chrome_aware_surface() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../✏️editor/🎭️modes/📨️responses/🪟️windows/📊️results/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let surface = definition().surface_kind;
    assert_eq!(surface.as_str(), fixture["surfaceKind"].as_str().unwrap());
    assert_eq!(serde_json::to_value(surface).unwrap(), fixture["surfaceKind"]);
}

#[test]
fn imported_timestamps_order_table_single_and_open() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../✏️editor/🎭️modes/📨️responses/🪟️windows/📊️results/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let case = &fixture["timestampOrder"];
    let mut snapshot = responses(4, 1);
    let revision = [7; 32];
    for (response, timestamp) in snapshot.responses.iter_mut().zip(case["timestamps"].as_array().unwrap()) { response.submitted_at = timestamp.as_u64().unwrap(); }
    let words = report_words(forms_play_labels(&view(Locale::En)), Locale::En);
    for (oldest, key) in [(true, "ascending"), (false, "descending")] {
        let state = FormsResultsWindowTransient { oldest_first: oldest, ..shown("table") };
        let expected: Vec<u32> = serde_json::from_value(case[key].clone()).unwrap();
        let report = crate::schema::response::report::report(&snapshot.definition, &snapshot.responses, query_of(&state), &words);
        assert_eq!(report.matched, expected);
        let table = rendered_at(&snapshot, Some(&revision), &state, Locale::En);
        let positions: Vec<_> = expected.iter().map(|position| table.find(&format!("response-{position}")).unwrap()).collect();
        assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
        for (index, position) in expected.iter().enumerate() {
            let opened = change(&snapshot, &revision, state.clone(), Some("open"), None, Some(&format!("response-{position}")), Locale::En);
            assert_eq!(opened.index, index as u32);
            assert!(rendered_at(&snapshot, Some(&revision), &opened, Locale::En).contains(&format!("Answer {position}")));
        }
    }
    for (response, timestamp) in snapshot.responses.iter_mut().zip(case["exactTimestamps"].as_array().unwrap()) { response.submitted_at = timestamp.as_str().unwrap().parse().unwrap(); }
    snapshot.responses.truncate(3);
    for (descending, key) in [(false, "exactAscending"), (true, "exactDescending")] {
        let order = crate::schema::response::report::report(&snapshot.definition, &snapshot.responses, ReportQuery { descending, ..Default::default() }, &words);
        assert_eq!(order.matched, serde_json::from_value::<Vec<u32>>(case[key].clone()).unwrap());
    }
}

#[test]
fn large_unordered_results_keep_and_reuse_ordered_positions() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut snapshot = responses(10_000, 3);
    let revision = [8; 32];
    snapshot.responses.swap(0, 9999);
    let state = shown("table");
    assert!(needs_report(&snapshot, &revision, &state, Locale::En));
    let words = report_words(forms_play_labels(&view(Locale::En)), Locale::En);
    let report = crate::schema::response::report::report(&snapshot.definition, &snapshot.responses, query_of(&state), &words);
    let kept = keep(&revision, state, &report, Locale::En);
    assert!(!needs_report(&snapshot, &revision, &kept, Locale::En));
    let table = rendered_at(&snapshot, Some(&revision), &kept, Locale::En);
    assert!(table.contains("response-9999") && !table.contains("response-0"));
    let opened = change(&snapshot, &revision, kept, Some("open"), None, Some("response-9999"), Locale::En);
    assert_eq!(opened.index, 0);
    assert!(rendered_at(&snapshot, Some(&revision), &opened, Locale::En).contains("Answer 9999"));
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
fn summary_shows_exact_wide_integer_range_and_bars() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut snapshot = responses(2, 1);
    for (response, value) in snapshot.responses.iter_mut().zip([9_007_199_254_740_992u64, 9_007_199_254_740_993]) {
        response.answers[0].kind = "number".into();
        response.answers[0].value = semio_framework_value::DslValue::Number(semio_framework_value::Number::UInt(value));
    }
    let tree = rendered_at(&snapshot, None, &shown("summary"), Locale::En);
    assert!(tree.contains("9007199254740992") && tree.contains("9007199254740993"));
    assert!(tree.contains("9007199254740992 – 9007199254740993"));
}

#[test]
fn large_sets_wait_for_statistics_and_keep_them_while_unchanged() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let snapshot = responses(10_000, 3);
    let state = shown("summary");
    assert!(!fits_inline(&snapshot) && needs_report(&snapshot, &REVISION, &state, Locale::En));
    assert!(rendered(&snapshot, &state, Locale::En).contains("Calculate Statistics"));
    assert!(!needs_report(&snapshot, &REVISION, &shown("table"), Locale::En));
    let windowed = rendered(&snapshot, &shown("table"), Locale::En);
    assert!(windowed.contains("response-9999") && !windowed.contains("response-5000"));
    let labels = forms_play_labels(&view(Locale::En));
    let words = report_words(labels, Locale::En);
    let mut builder = crate::schema::response::report::ReportBuilder::new(&snapshot.definition, query_of(&state), &words);
    let mut turns = 0;
    while !builder.advance(&snapshot.responses, &words, 250) { turns += 1; assert_eq!(builder.done(), turns * 250); }
    let kept = keep(&REVISION, state, &builder.finish(), Locale::En);
    assert!(!needs_report(&snapshot, &REVISION, &kept, Locale::En) && needs_report(&snapshot, &REVISION, &kept, Locale::De));
}

#[test]
fn a_large_report_is_invalidated_by_an_interior_response_edit() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../✏️editor/🎭️modes/📨️responses/🪟️windows/📊️results/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let case = &fixture["reportInvalidation"];
    let mut snapshot = responses(case["count"].as_u64().unwrap() as usize, case["answersPerResponse"].as_u64().unwrap() as usize);
    let state = FormsResultsWindowTransient { search: case["query"].as_str().unwrap().into(), ..shown("summary") };
    let words = report_words(forms_play_labels(&view(Locale::En)), Locale::En);
    let calculate = |snapshot: &FormsSnapshot| crate::schema::response::report::report(&snapshot.definition, &snapshot.responses, query_of(&state), &words);
    let report = calculate(&snapshot);
    assert!(report.matched.is_empty());
    let kept = keep(&REVISION, state.clone(), &report, Locale::En);
    assert!(!needs_report(&snapshot, &REVISION, &kept, Locale::En));
    assert!(rendered(&snapshot, &kept, Locale::En).contains("No response matches"));
    assert!(rendered_at(&snapshot, None, &kept, Locale::En).contains("Calculate Statistics"));
    let edited = case["editedResponse"].as_u64().unwrap() as usize;
    snapshot.responses[edited].answers[0].value = semio_framework_value::DslValue::String(case["editedAnswer"].as_str().unwrap().into());
    let expected: Vec<u32> = serde_json::from_value(case["expectedMatches"].clone()).unwrap();
    let edited_revision = [2; 32];
    assert!(needs_report(&snapshot, &edited_revision, &kept, Locale::En));
    assert!(rendered_at(&snapshot, Some(&edited_revision), &kept, Locale::En).contains("Calculate Statistics"));
    let response_id = snapshot.responses[edited].id.as_str();
    assert_eq!(change(&snapshot, &edited_revision, kept, Some("open"), None, Some(response_id), Locale::En).view, "summary");
    let edited_report = calculate(&snapshot);
    assert_eq!(edited_report.matched, expected);
    let updated = keep(&edited_revision, state, &edited_report, Locale::En);
    assert!(!needs_report(&snapshot, &edited_revision, &updated, Locale::En));
    assert_eq!(change(&snapshot, &edited_revision, updated, Some("open"), None, Some(response_id), Locale::En).view, "single");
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
    let kept = keep(&REVISION, state.clone(), &crate::schema::response::report::report(&snapshot.definition, &snapshot.responses, query_of(&state), &words), Locale::En);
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
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../✏️editor/🎭️modes/📨️responses/🪟️windows/📊️results/🧪️tests/🧫️fixtures/🔣️answers.json")).unwrap();
    let mut snapshot = FormsSnapshot::default();
    snapshot.definition = semio_framework_pack_json::from_json_str(&fixture["definition"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    snapshot.responses = vec![semio_framework_pack_json::from_json_str(&fixture["response"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()];
    let tall = ViewModel { tree_viewport_rows: Some(64), ..view(Locale::En) };
    let whole = |state: &FormsResultsWindowTransient| semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(render(&snapshot, Some(&REVISION), state, forms_play_labels(&tall), &tall).unwrap())).unwrap();
    let trees = whole(&shown("summary")) + &whole(&FormsResultsWindowTransient { view: "single".into(), ..Default::default() });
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

#[test]
fn response_status_owns_scrolling_and_only_offers_admitted_controls() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../✏️editor/🎭️modes/📨️responses/🪟️windows/📊️results/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for locale in [Locale::En, Locale::De] {
        let view = view(locale);
        for case in fixture["responsePane"].as_array().unwrap() {
            let snapshot = responses(case["count"].as_u64().unwrap() as usize, 1);
            let state = FormsResultsWindowTransient { search: case["query"].as_str().unwrap().into(), ..shown(case["view"].as_str().unwrap()) };
            let root = render(&snapshot, Some(&REVISION), &state, forms_play_labels(&view), &view).unwrap();
            let scrolls = matches!(root.layout, semio_ui_contract::LayoutSpec::Scroll(semio_ui_contract::ScrollLayout {
                axes: semio_ui_contract::ScrollAxes::Vertical,
                sizing: semio_ui_contract::Sizing::Fill,
                ..
            }));
            assert_eq!(scrolls, case["scroll"].as_bool().unwrap(), "{case}");
            let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(root)).unwrap();
            if let Some(status) = case["status"].as_str() { assert!(json.contains(&format!("forms-responses.{status}")), "{case}"); }
            for key in ["query", "exports"] {
                assert_eq!(json.contains(&format!("forms-responses.{key}")), case["controls"].as_bool().unwrap(), "{case} {key}");
            }
            assert!(json.contains("forms-responses.import"), "{case}");
        }
    }
}
