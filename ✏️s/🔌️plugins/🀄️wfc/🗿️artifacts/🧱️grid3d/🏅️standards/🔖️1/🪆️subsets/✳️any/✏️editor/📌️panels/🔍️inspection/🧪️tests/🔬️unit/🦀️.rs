//! 🔍️ What the inspector shows per selection, in both languages, against the shared fixture.

use super::*;
use semio_ui_locale::Terminology;

fn keys(node: &BuiltNode, out: &mut Vec<String>) {
    out.push(node.key.as_str().to_string());
    for child in node.children.iter() {
        keys(child, out);
    }
}

/// 🧹️ Retires a built tree inside the arena that holds its values.
fn retire(tree: BuiltNode) {
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(tree)).expect("the tree retires");
}

#[test]
fn every_selection_shows_its_sections_in_english_and_german() {
    let document = crate::examples::blocks::snapshot();
    let fixture: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../📌️panels/🔍️inspection/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let names = |value: &serde_json::Value| value.as_array().unwrap().iter().map(|name| name.as_str().unwrap().to_string()).collect::<Vec<_>>();
    for locale in Locale::ALL {
        for case in fixture["cases"].as_array().unwrap() {
            let _arena = semio_ui_contract::testkit::UiArenaFixture::new();
            let tree = render(&document, &Grid3dWindowConfig::default(), &names(&case["selected"]), None, &ViewModel::new(locale, Terminology::Native)).expect("the inspector builds");
            let mut found = Vec::new();
            keys(&tree, &mut found);
            for section in names(&case["sections"]) {
                assert!(found.contains(&format!("{ROOT}.{section}")), "{}: section {section}", case["name"]);
            }
            for row in names(&case["rows"]) {
                assert!(found.contains(&row), "{}: row {row} in {found:?}", case["name"]);
            }
            retire(tree);
        }
    }
}
