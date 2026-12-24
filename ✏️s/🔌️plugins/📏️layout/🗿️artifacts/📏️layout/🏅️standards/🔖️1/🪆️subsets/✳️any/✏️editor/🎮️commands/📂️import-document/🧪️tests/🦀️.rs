use super::*;
use crate::export_json::{ExportJson, handle as export_json};
use crate::import_document_request::{ImportDocumentRequest, handle as request};
use semio_plugin::{AppOperationContext, HistoryView};

fn fixture() -> serde_json::Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap() }

fn operation() -> AppOperationContext {
    AppOperationContext { app_instance_id: 1, parent_document_id: "layout-a".into(), operation_id: 1, generation: 1, canonical_base_revision: [0; 32], retained: Default::default(), authoring_seed: "open".into() }
}

fn data_url(mime: &str, source: &str) -> String { format!("data:{mime};base64,{}", semio_framework_io_base64::base64_standard_encode(source.as_bytes())) }

#[test]
fn an_opened_file_replaces_the_document_and_brings_its_drawings() {
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let history = HistoryView::empty();
    let config = LayoutConfig::default();
    let doc = ArtifactView::with_operation(&document, &history, operation());
    for case in fixture()["opens"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let command = ImportDocument { payload: data_url(case["mime"].as_str().unwrap(), case["source"].as_str().unwrap()), name: name.into() };
        let emit = handle(&command, &doc, &ConfigView { snapshot: &config, window: None }).unwrap_or_else(|fault| panic!("{name}: {fault:?}"));
        let [LayoutMutation::ReplaceDocument(replaced)] = emit.artifact_mutations.as_slice() else { panic!("{name}: one replacing edit") };
        let stories: Vec<&str> = replaced.document.stories.iter().map(|story| story.content.as_str()).collect();
        assert_eq!(serde_json::json!(stories), case["stories"], "{name}");
        assert_eq!(emit.child_preparations.len() as u64, case["drawings"].as_u64().unwrap(), "{name}");
    }
}

#[test]
fn unreadable_hand_overs_are_refused_without_an_edit() {
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let history = HistoryView::empty();
    let config = LayoutConfig::default();
    let doc = ArtifactView::with_operation(&document, &history, operation());
    for case in fixture()["refusals"].as_array().unwrap() {
        let command = ImportDocument { payload: case["payload"].as_str().unwrap().into(), name: case["name"].as_str().unwrap().into() };
        let fault = handle(&command, &doc, &ConfigView { snapshot: &config, window: None }).err().unwrap_or_else(|| panic!("{case}"));
        assert_eq!(fault.code.as_str(), case["code"].as_str().unwrap(), "{case}");
    }
}

#[test]
fn opening_asks_for_every_document_format_and_json_exports_what_opens_again() {
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let history = HistoryView::empty();
    let config = LayoutConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let doc = ArtifactView::with_operation(&document, &history, operation());
    let asked = request(&ImportDocumentRequest {}, &doc, &cfg).unwrap();
    let Some(Effect::RequestFileOpen { accept, import_action, .. }) = asked.effects.first() else { panic!("file request") };
    assert_eq!(import_action, "importDocument");
    assert!(DOCUMENT_FORMATS.iter().all(|(extension, _)| accept.split(',').any(|entry| entry == format!(".{extension}"))));
    let written = export_json(&ExportJson {}, &doc, &cfg).unwrap();
    let Some(Effect::DownloadMediaExport { filename, data, .. }) = written.effects.first() else { panic!("download") };
    assert!(filename.ends_with(".json"));
    let emit = handle(&ImportDocument { payload: data_url("application/json", data), name: filename.clone() }, &doc, &cfg);
    let emit = emit.unwrap();
    let [LayoutMutation::ReplaceDocument(replaced)] = emit.artifact_mutations.as_slice() else { panic!("one edit") };
    assert_eq!(replaced.document, document);
}
