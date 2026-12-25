//! 🧪️ Laws of the authored example documents, driven by the shared cases.
//! @see 🧫️cases/🧫️cases.json

use semio_s_artifact_layout_layout_editor_panels::{preflight::run_layout_preflight, terminology::LayoutLabels};
use semio_s_artifact_layout_layout_model::{io::text::snapshot::{parse_dsl, print_dsl}, snapshot::LayoutSnapshot, validation::validate_document, Frame};
use semio_ui_locale::{AppLabels, Locale, Terminology};

fn findings(document: &LayoutSnapshot, locale: Locale) -> Vec<(String, String, String)> {
    for _ in 0..100_000 {
        let issues = run_layout_preflight(document, LayoutLabels::labels(locale, Terminology::Native));
        if issues.iter().all(|issue| issue.code != "card.checking") {
            return issues.into_iter().filter(|issue| issue.severity != "info").map(|issue| (issue.severity, issue.code, issue.message)).collect();
        }
    }
    panic!("preflight never finished checking the cards")
}

fn source(id: &str) -> String {
    [crate::demo::source(), crate::linked_asset::source()]
        .into_iter().find(|example| example.id() == id).unwrap_or_else(|| panic!("unknown example {id}")).document()
}

#[test]
fn every_authored_example_is_canonical_valid_clean_and_as_described() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🧫️cases/🧫️cases.json")).unwrap();
    for expected in cases["documents"].as_array().unwrap() {
        let id = expected["id"].as_str().unwrap();
        let text = source(id);
        let document = parse_dsl(&text).unwrap_or_else(|error| panic!("{id}: {error}"));
        assert_eq!(print_dsl(&document), text, "{id} is not canonical");
        validate_document(&document).unwrap_or_else(|refusal| panic!("{id}: {refusal}"));
        let frames: Vec<&Frame> = document.pages.iter().flat_map(|page| &page.frames).collect();
        let mut kinds: Vec<&str> = frames.iter().filter_map(|frame| match frame { Frame::Card { card_kind, .. } => Some(card_kind.as_str()), _ => None }).collect();
        kinds.sort_unstable();
        kinds.dedup();
        assert_eq!(document.pages.len() as u64, expected["pages"].as_u64().unwrap(), "{id}");
        assert_eq!(frames.len() as u64, expected["frames"].as_u64().unwrap(), "{id}");
        assert_eq!(serde_json::json!(kinds), expected["cardKinds"], "{id}");
        assert!(frames.iter().all(|frame| !matches!(frame, Frame::Card { content, .. } if content == "{}")), "{id} has an empty card");
        for locale in [Locale::En, Locale::De] {
            let allowed = expected["allowedWarnings"].as_array().unwrap();
            let refused: Vec<String> = findings(&document, locale).into_iter().filter(|(severity, code, _)| severity != "warning" || !allowed.iter().any(|row| row == code.as_str())).map(|(severity, code, message)| format!("{severity} {code}: {message}")).collect();
            assert_eq!(refused, Vec::<String>::new(), "{id}");
        }
    }
}
