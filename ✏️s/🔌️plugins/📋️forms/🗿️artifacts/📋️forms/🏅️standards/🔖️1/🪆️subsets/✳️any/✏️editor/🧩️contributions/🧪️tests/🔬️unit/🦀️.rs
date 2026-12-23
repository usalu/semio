use super::*;
use crate::editor::forms::terminology::forms_play_labels;
use semio_framework_test_fixtures::fixture_text;

fn vectors() -> serde_json::Value {
    serde_json::from_str(fixture_text!("../../../../🧩️extensions/🧪️tests/🧫️fixtures/🔣️registry.json")).unwrap()
}

fn view(locale: semio_ui_locale::Locale) -> semio_plugin::ViewModel {
    semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native)
}

#[test]
fn the_catalogue_offers_each_resolved_kind_once() {
    let vectors = vectors();
    let contributions = semio_framework::parse_contributions(&vectors["contributions"].to_string());
    let offered: Vec<String> = catalogue_kinds(&contributions, &view(semio_ui_locale::Locale::En)).into_iter().skip(FORM_BUILTIN_KINDS.len()).map(|(kind, _, _)| kind).collect();
    let expected: Vec<String> = vectors["expected"]["kinds"].as_array().unwrap().iter().map(|row| row["questionKind"].as_str().unwrap().to_owned()).collect();
    assert_eq!(offered, expected);
}

#[test]
fn every_refused_contribution_is_named_to_the_author_in_english_and_german() {
    let vectors = vectors();
    let contributions = semio_framework::parse_contributions(&vectors["contributions"].to_string());
    let expected = vectors["expected"]["problems"].as_array().unwrap();
    for (locale, word) in [(semio_ui_locale::Locale::En, "already provided by"), (semio_ui_locale::Locale::De, "bereits bereitgestellt von")] {
        let lines = question_kind_problem_lines(&contributions, forms_play_labels(&view(locale)), None);
        assert_eq!(lines.len(), expected.len());
        for (line, problem) in lines.iter().zip(expected) {
            assert!(line.starts_with(problem["pluginId"].as_str().unwrap()), "{line}");
            if problem["code"] == "duplicate" {
                assert!(line.contains(word) && line.contains("playbook-module-procedural") && line.contains("flow"), "{line}");
            }
        }
        assert_eq!(question_kind_problem_lines(&contributions, forms_play_labels(&view(locale)), Some("flow")).len(), 1);
    }
}
