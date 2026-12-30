//! 🧪️ The stated-zero field against its language-neutral vectors: which entries it offers, its texts, and what a saved draft writes.

use super::*;
use semio_s_plugin_norm_compliance::{ClauseId, Remedy, SubjectRef};
use serde_json::{json, Value};

fn fixture() -> Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("vectors")
}

fn text(value: &Value) -> &'static str {
    Box::leak(value.as_str().expect("text").to_owned().into_boxed_str())
}

fn offered(fixture: &Value, case: &Value) -> Vec<StatedZeroField> {
    let paths: Vec<_> = fixture["paths"].as_array().expect("paths").iter().map(|rule| ZeroPath { template: text(&rule["template"]), member: rule["member"].as_str().map(|_| text(&rule["member"])), used: true, hint: (text(&rule["hintEn"]), text(&rule["hintDe"])) }).collect();
    let statements: Vec<_> = fixture["statements"].as_array().expect("statements").iter().map(|row| StatedZero { path: text(&row["path"]).into(), reason: text(&row["reason"]).into() }).collect();
    let check = case["check"].as_object().map(|check| {
        let copy = LocalizedCopy::new("Check", "Nachweis");
        let row = CheckResult::assess("check", "1", ClauseId::new("Norm", "1", "1"), SubjectRef::new("row", text(&check["subject"]), copy.clone()), copy.clone()).status(if check["open"] == true { CheckStatus::UnverifiedBasis } else { CheckStatus::Fail }).explanation(copy.clone());
        check["remedies"].as_array().expect("remedies").iter().fold(row.remedies_attached_by("test"), |row, remedy| row.remedy(Remedy::advisory(SubjectRef::new("row", text(&remedy[0]), LocalizedCopy::new(text(&remedy[1]), text(&remedy[2]))), copy.clone()))).build()
    });
    let concerns = case["concerns"].as_str().expect("concerns");
    fields(check.as_ref(), &statements, &paths, |path| !concerns.is_empty() && path.starts_with(concerns))
}

#[test]
fn every_case_offers_its_entries_with_both_texts() {
    let fixture = fixture();
    for case in fixture["cases"].as_array().expect("cases") {
        let found: Vec<_> = offered(&fixture, case).into_iter().map(|field| json!({ "entry": field.entry, "reason": field.reason, "en": field.heading.en, "de": field.heading.de })).collect();
        assert_eq!(json!(found), case["expected"], "{}", case["id"]);
    }
}

#[test]
fn a_saved_draft_writes_its_text_as_the_reason() {
    for case in fixture()["written"].as_array().expect("written") {
        let mut written = None;
        let _ = crate::dispatch_set_field(&(), text(&case["path"]), text(&case["text"]), |(), edit| -> Result<Vec<()>, String> {
            written = Some(edit.clone());
            Err("recorded".into())
        });
        let value = case["value"].as_str().map_or(semio_framework_value::DslValue::Null, |value| semio_framework_value::DslValue::String(value.into()));
        assert_eq!(written, Some(crate::NormEdit::SetField { path: text(&case["path"]).into(), value }), "{case}");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_field_shows_its_heading_and_saves_at_the_entry_in_both_languages() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture = fixture();
    let case = &fixture["cases"][1];
    for (locale, key, save) in [(Locale::En, "en", "State the 0"), (Locale::De, "de", "0 bestätigen")] {
        let nodes = render(offered(&fixture, case), locale, UiPublicationRevision(7)).expect("field");
        let scene: semio_plugin::TextEditorScene = semio_plugin::artifact_app_laws::built_surface_scene(nodes[1].children.iter().nth(1).expect("editor")).expect("text scene");
        let settings: Value = serde_json::from_str(scene.settings_json.as_deref().expect("draft settings")).expect("settings");
        assert_eq!((&settings["applyLabel"], &settings["editArguments"]["path"]), (&json!(save), &json!("products[id=a].authorityMin.statedZero")));
        let shown = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(crate::handcrafted_panels::stack(nodes).expect("stack"))).expect("projection");
        let heading = case["expected"][0][key].as_str().expect("heading");
        assert!(shown.contains(heading), "{heading}: {shown}");
    }
}
