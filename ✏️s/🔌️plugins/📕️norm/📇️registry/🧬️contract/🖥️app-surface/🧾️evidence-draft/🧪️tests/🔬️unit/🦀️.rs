//! 🧪️ The evidence draft against its language-agnostic vectors, the published settings read by `serde_json`.

use super::*;
use serde_json::{json, Value};

/// 🗣️ Hands the fixture copy to [`DraftCopy`], which borrows for the whole process.
fn copy(value: &Value) -> DraftCopy {
    let text = |key: &str| -> &'static str { Box::leak(value[key].as_str().expect("copy text").to_owned().into_boxed_str()) };
    DraftCopy { name: text("name"), save: text("save"), syntax: text("syntax"), validation: text("validation"), instructions: text("instructions") }
}

#[semio_framework_async_macros::async_test]
async fn a_draft_saves_the_record_at_its_path_in_both_languages_also_without_a_record() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("vectors");
    let path = fixture["path"].as_str().expect("path");
    for case in fixture["cases"].as_array().expect("cases") {
        let (locale, index) = if case["locale"] == "de" { (Locale::De, 1) } else { (Locale::En, 0) };
        let text = case["text"].as_str().expect("text");
        let draft = || render("norm-evidence".into(), path, text.into(), locale, UiPublicationRevision(fixture["revision"].as_u64().expect("revision")), [copy(&fixture["copies"][0]), copy(&fixture["copies"][1])]).expect("draft");
        let node = draft();
        let scene: semio_plugin::TextEditorScene = semio_plugin::artifact_app_laws::built_surface_scene(node.children.iter().nth(1).expect("editor")).expect("text scene");
        assert_eq!(scene.buffer, text);
        let settings: Value = serde_json::from_str(scene.settings_json.as_deref().expect("draft settings")).expect("settings");
        let expected = json!({
            "readOnly": false, "editAction": "setField", "editArgument": "valueJson", "editArguments": { "path": path }, "commit": "explicit",
            "publicationRevision": fixture["revision"].to_string(), "applyLabel": fixture["copies"][index]["save"], "discardLabel": case["discard"],
            "conflictLabel": case["conflict"], "applyingLabel": case["applying"], "cancelLabel": case["cancel"], "failedLabel": case["failed"],
            "syntaxErrorLabel": fixture["copies"][index]["syntax"], "validationErrorLabel": fixture["copies"][index]["validation"],
            "pathLabel": case["pathLabel"], "lineLabel": case["line"], "columnLabel": case["column"]
        });
        assert_eq!(settings, expected);
        let projected = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(draft())).expect("projection");
        assert!(projected.contains(fixture["copies"][index]["instructions"].as_str().expect("instructions")), "{projected}");
    }
}
