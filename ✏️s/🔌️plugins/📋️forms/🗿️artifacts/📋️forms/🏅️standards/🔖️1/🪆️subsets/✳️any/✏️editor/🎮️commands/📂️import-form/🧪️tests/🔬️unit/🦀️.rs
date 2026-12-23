use crate::editor::forms::commands::import_form::{handle, plan, ImportForm, ImportRun, ImportTurn};
use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::FormsSnapshot;
use protocol::{ColdMutation, Mutation};
use semio_plugin::{ArtifactView, ConfigView, Effect};
use semio_framework_test_fixtures::fixture_text;

fn current() -> FormsSnapshot {
    semio_framework_pack_json::from_json_str(fixture_text!("../../../🧪️tests/🧫️fixtures/🔬️contract/💾️persistence/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
}

fn applied(base: &FormsSnapshot, incoming: &plan::ImportedForm) -> FormsSnapshot {
    plan::import_operations(base, incoming).into_iter().fold(base.clone(), |state, mutation| protocol::apply_diff_cold(mutation.diff(&state).diff(), &state).expect("valid import event"))
}

#[test]
fn every_refusal_names_its_place() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../🎮️commands/📂️import-form/🧪️tests/🧫️fixtures/🔣️refusals.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let problem = plan::read_import(case["name"].as_str().unwrap(), case["content"].as_str().unwrap().as_bytes()).expect_err("refused");
        assert_eq!(problem.code, case["code"].as_str().unwrap(), "{}", case["name"]);
        assert_eq!(u64::from(problem.line), case["line"].as_u64().unwrap(), "{}", case["name"]);
        assert_eq!(u64::from(problem.column), case["column"].as_u64().unwrap(), "{}", case["name"]);
        assert_eq!(problem.path, case["path"].as_str().unwrap(), "{}", case["name"]);
    }
}

#[test]
fn a_question_table_appends_and_previews_its_change() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../🎮️commands/📂️import-form/🧪️tests/🧫️fixtures/🔣️append.json")).unwrap();
    let base = current();
    let incoming = plan::read_import(fixture["name"].as_str().unwrap(), fixture["content"].as_str().unwrap().as_bytes()).expect("readable table");
    let summary = plan::import_summary(&base, &incoming);
    assert_eq!(serde_json::from_str::<serde_json::Value>(&plan::encode(&summary)).unwrap(), fixture["summary"]);
    let next = applied(&base, &incoming);
    assert_eq!(next.definition.steps.len(), base.definition.steps.len() + 1);
    assert_eq!(next.definition.steps.last().unwrap().title, "service");
    assert_eq!(next.responses, base.responses);
    let again = applied(&next, &incoming);
    let ids: std::collections::HashSet<&str> = again.definition.steps.iter().flat_map(|step| &step.blocks).map(|question| question.id.as_str()).collect();
    assert_eq!(ids.len(), again.definition.steps.iter().map(|step| step.blocks.len()).sum::<usize>(), "a second import takes fresh ids");
}

#[test]
fn a_backup_restores_settings_design_and_missing_responses_into_another_form() {
    let mut source = current();
    source.definition.description = Some("About".into());
    source.definition.settings = Some(crate::schema::definition::FormsSettings { closed: Some(true), ..Default::default() });
    let incoming = plan::read_import("backup.json", semio_framework_pack_json::to_json_string(&source).as_bytes()).expect("readable backup");
    let base = crate::schema::empty_forms_snapshot();
    let summary = plan::import_summary(&base, &incoming);
    assert_eq!(summary.responses_added as usize, source.responses.len());
    assert!(summary.settings);
    let restored = applied(&base, &incoming);
    assert_eq!(restored.definition, source.definition);
    assert_eq!(restored.title, source.title);
    assert_eq!(restored.responses, source.responses);
    assert_eq!(restored.id, base.id);
    assert!(plan::import_summary(&restored, &incoming).changes_nothing());
}

#[test]
fn a_pick_holds_a_preview_and_changes_nothing() {
    let base = current();
    let history = semio_plugin::HistoryView::empty();
    let config = FormsConfig::default();
    let (doc, cfg) = (ArtifactView::new(&base, &history), ConfigView { snapshot: &config, window: None });
    let opened = handle(&ImportForm::default(), &doc, &cfg).unwrap();
    assert!(matches!(opened.effects.as_slice(), [Effect::RequestFileOpen { import_action, .. }] if import_action == "importForm"));
    let data = semio_framework_io_base64::base64_standard_encode(b"label\nAge\n");
    let picked = handle(&ImportForm { payload: format!("data:text/csv;base64,{data}"), name: "more.csv".into(), expected: String::new() }, &doc, &cfg).unwrap();
    assert!(picked.artifact_mutations.is_empty());
    let [FormsConfigMutation::ReplaceConfig(held)] = picked.config_mutations.as_slice() else { panic!("one held preview") };
    let preview: plan::ImportPreview = plan::decode(&held.config.import_preview).expect("preview");
    assert_eq!(preview.summary.expect("summary").questions_added, 1);
    let waiting = ConfigView { snapshot: &held.config, window: None };
    let applied = crate::editor::forms::commands::apply_import::handle(&crate::editor::forms::commands::apply_import::ApplyImport {}, &doc, &waiting).unwrap();
    assert!(!applied.artifact_mutations.is_empty());
    let [FormsConfigMutation::ReplaceConfig(cleared)] = applied.config_mutations.as_slice() else { panic!("the preview is cleared") };
    assert!(cleared.config.import_preview.is_empty() && cleared.config.import_document.is_empty());
    assert!(crate::editor::forms::commands::apply_import::handle(&crate::editor::forms::commands::apply_import::ApplyImport {}, &doc, &cfg).is_err());
}

fn backup_with(responses: usize) -> FormsSnapshot {
    let mut source = current();
    let template = source.responses[0].clone();
    source.responses = (0..responses).map(|index| { let mut response = template.clone(); response.id = format!("r{index} ]}},\"["); response }).collect();
    source
}

/// 🧵️ Each submission takes its own turn, so progress moves and a cancelled run publishes nothing.
#[test]
fn an_import_runs_in_turns_and_can_be_cancelled() {
    let source = backup_with(40);
    let text = serde_json::to_string_pretty(&serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&source)).unwrap()).unwrap();
    let payload = ImportForm { payload: format!("data:application/json;base64,{}", semio_framework_io_base64::base64_standard_encode(text.as_bytes())), name: "backup.json".into(), expected: String::new() };
    let base = crate::schema::empty_forms_snapshot();
    let config = FormsConfig::default();
    let mut run = ImportRun::default();
    let mut stages = Vec::new();
    let emit = loop {
        match run.advance(&payload, &base, &config).unwrap() {
            ImportTurn::Working(stage) => stages.push(stage),
            ImportTurn::Done(emit) => break emit,
        }
    };
    assert_eq!(stages.iter().filter(|stage| **stage == "responses").count(), 41);
    assert_eq!(stages.iter().filter(|stage| **stage == "planning").count(), 41);
    assert!(stages.len() < ImportRun::work_items(payload.payload.len()));
    assert!(emit.artifact_mutations.is_empty());
    let mut cancelled = ImportRun::default();
    cancelled.advance(&payload, &base, &config).unwrap();
    cancelled.advance(&payload, &base, &config).unwrap();
    cancelled.cancel();
    assert!(cancelled.is_empty());
    assert!(cancelled.advance(&payload, &base, &config).is_err());
    assert_eq!(plan::read_import("backup.json", text.as_bytes()).unwrap().responses, source.responses);
}

#[test]
fn a_broken_or_repeated_submission_is_named() {
    let source = backup_with(3);
    let mut value: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&source)).unwrap();
    value["responses"][2]["id"] = value["responses"][0]["id"].clone();
    let problem = plan::read_import("backup.json", value.to_string().as_bytes()).expect_err("repeated id");
    assert_eq!((problem.code.as_str(), problem.path.as_str()), ("field", "responses[2]"));
    let text = serde_json::to_string_pretty(&serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&source)).unwrap()).unwrap();
    let line = text.lines().position(|line| line.contains("\"submittedAt\"")).unwrap();
    let broken: Vec<&str> = text.lines().enumerate().map(|(index, text)| if index == line { "      oops," } else { text }).collect();
    let problem = plan::read_import("backup.json", broken.join("\n").as_bytes()).expect_err("syntax");
    assert_eq!((problem.code.as_str(), problem.line as usize, problem.column), ("syntax", line + 1, 7));
}
