//! 🧪️ Laws of the authored example documents, driven by the shared cases.
//! @see 🧫️cases/🧫️cases.json

use semio_s_artifact_layout_layout_editor_panels::{preflight::{preflight_rows, run_layout_preflight, PreflightIssue}, terminology::LayoutLabels};
use semio_s_artifact_layout_layout_model::{io::text::snapshot::{parse_dsl, print_dsl}, snapshot::LayoutSnapshot, validation::validate_document, Frame};
use semio_ui_locale::{AppLabels, Locale, Terminology};

fn findings(document: &LayoutSnapshot, locale: Locale) -> Vec<(String, String, String)> {
    checked(document, locale).into_iter().filter(|issue| issue.severity != "info").map(|issue| (issue.severity, issue.code, issue.message)).collect()
}

fn checked(document: &LayoutSnapshot, locale: Locale) -> Vec<PreflightIssue> {
    for _ in 0..100_000 {
        let issues = run_layout_preflight(document, LayoutLabels::labels(locale, Terminology::Native));
        if issues.iter().all(|issue| issue.code != "card.checking" && issue.code != "text.checking") {
            return issues;
        }
    }
    panic!("preflight never finished checking the cards and the text")
}

fn source(id: &str) -> String {
    [crate::demo::source(), crate::linked_asset::source(), crate::brochure::source(), crate::poster::source(), crate::performance::source()]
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

const SHIPPED: [&str; 5] = ["demo", "linked-asset", "brochure", "poster", "performance"];

#[test]
fn every_shipped_example_round_trips_is_valid_and_only_the_demo_misses_a_link() {
    for id in SHIPPED {
        let document = parse_dsl(&source(id)).unwrap_or_else(|error| panic!("{id}: {error}"));
        let printed = print_dsl(&document);
        assert_eq!(print_dsl(&parse_dsl(&printed).unwrap_or_else(|error| panic!("{id}: {error}"))), printed, "{id} does not round-trip");
        validate_document(&document).unwrap_or_else(|refusal| panic!("{id}: {refusal}"));
        for locale in [Locale::En, Locale::De] {
            let errors: Vec<String> = findings(&document, locale).into_iter().filter(|(severity, ..)| severity == "error").map(|(_, code, _)| code).collect();
            assert_eq!(errors, if id == "demo" { vec!["asset.missing".to_string()] } else { Vec::new() }, "{id}");
        }
    }
}

#[test]
fn no_shipped_example_has_an_overset_text_frame_and_every_issue_row_is_unique() {
    for id in SHIPPED {
        let document = parse_dsl(&source(id)).unwrap_or_else(|error| panic!("{id}: {error}"));
        for locale in [Locale::En, Locale::De] {
            let rows = preflight_rows(checked(&document, locale));
            let overset: Vec<&str> = rows.iter().filter(|(_, issue)| issue.code == "text.overset" || issue.code == "text.unchecked").map(|(key, _)| key.as_str()).collect();
            assert_eq!(overset, Vec::<&str>::new(), "{id}");
            let keys: std::collections::HashSet<&str> = rows.iter().map(|(key, _)| key.as_str()).collect();
            assert_eq!(keys.len(), rows.len(), "{id}");
        }
    }
}

/// 🖨️ Writes the canonical text of every shipped example as `<id>.dsl.semio` into the folder `SEMIO_LAYOUT_EXAMPLES_OUT` names; without that variable it does nothing.
#[test]
fn canonical_examples_are_written_on_request() {
    let Some(folder) = std::env::var_os("SEMIO_LAYOUT_EXAMPLES_OUT").map(std::path::PathBuf::from) else { return };
    std::fs::create_dir_all(&folder).unwrap();
    for id in SHIPPED {
        let document = parse_dsl(&source(id)).unwrap_or_else(|error| panic!("{id}: {error}"));
        std::fs::write(folder.join(format!("{id}.dsl.semio")), print_dsl(&document)).unwrap();
    }
}
