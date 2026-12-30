//! 🏷️ An example keeps the promise of its name.

use pack::snapshot::ArtifactDsl;
use semio_s_artifact_norm_iso16757_inferences::evaluate;

/// 🤝️ What the id promises: `demo` and `…-pass` have no failing row, `broken` and `…-fail` have at least one, any other id promises nothing.
fn promises_failure(id: &str) -> Option<bool> {
    if id == "demo" || id.ends_with("-pass") {
        Some(false)
    } else if id == "broken" || id.ends_with("-fail") {
        Some(true)
    } else {
        None
    }
}

#[test]
fn every_example_keeps_the_promise_of_its_name() {
    let examples = [(crate::demo::ID, crate::demo::PRIMARY_TEXT), (crate::broken::ID, crate::broken::PRIMARY_TEXT), (crate::ifc_box::ID, crate::ifc_box::PRIMARY_TEXT)];
    for (id, text) in examples {
        let document = <semio_s_artifact_norm_iso16757_model::Iso16757Snapshot as ArtifactDsl>::parse_dsl(text).unwrap_or_else(|error| panic!("{id}: {error:?}"));
        let report = evaluate(&document);
        let failing: Vec<_> = report.failing().map(|check| check.id.as_str()).collect();
        if let Some(fails) = promises_failure(id) {
            assert_eq!(!failing.is_empty(), fails, "{id}: {failing:?}");
        }
    }
}

/// 🌍️ The document the web check list edits is the example the page opens.
#[test]
fn the_document_of_the_web_check_list_is_the_demo() {
    let demo = <semio_s_artifact_norm_iso16757_model::Iso16757Snapshot as ArtifactDsl>::parse_dsl(crate::demo::PRIMARY_TEXT).unwrap_or_else(|error| panic!("{error:?}"));
    let edited = semio_s_artifact_norm_iso16757_io::text::snapshot::decode_iso16757_snapshot_json(include_str!("../../../🧪️tests/🧫️fixtures/🧬️mutations/🚦️change-script-limits/✅apply/🔣️.before.json")).expect("document");
    assert_eq!(demo, edited);
}
