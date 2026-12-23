use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::export_qc_report;
use semio_s_artifact_remodel_remodeling_editor::editor::remodeling::RemodelingCommand;
use crate::editor::remodeling::unit_tests::context::{app, dispatch};

/// 📤️ Exporting a report the document does not have yet is a no-op, not an error.
#[semio_framework_async_macros::async_test]
async fn export_qc_report_is_a_no_op_without_a_report() {
    let mut app = app().await;
    let result = dispatch(&mut app, RemodelingCommand::ExportQcReport(export_qc_report::ExportQcReport {})).await;
    assert!(!result.edited_document(), "{:?}", result.lanes);
    assert!(matches!(result.requested_effects.as_slice(), [semio_plugin::Effect::Notify { message }] if message == "No quality report yet. Run a reconstruction first."), "{:?}", result.requested_effects);
}

/// 🗣️ The export says what it did in the language of the view and stays silent without one.
#[test]
fn export_qc_report_words_its_outcome_in_both_languages() {
    use semio_plugin::{ArtifactView, Effect, HistoryView, ViewModel};
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️cases/🔣️.json")).expect("QC export cases");
    let history = HistoryView::empty();
    for case in fixture["cases"].as_array().expect("cases") {
        let mut scene = RemodelingSnapshot::default();
        scene.results.qc = if case["report"].is_null() { None } else { Some(serde_json::from_value(case["report"].clone()).expect("QC report")) };
        let doc = ArtifactView::new(&scene, &history);
        assert!(export_qc_report::notice(&doc, None).is_empty());
        for (locale, key) in [(semio_ui_locale::Locale::En, "en"), (semio_ui_locale::Locale::De, "de")] {
            let view = ViewModel::new(locale, semio_ui_locale::Terminology::Native);
            let notices = export_qc_report::notice(&doc, Some(&view));
            assert!(matches!(notices.as_slice(), [Effect::Notify { message }] if message == case["notice"][key].as_str().expect("notice")), "{} {key}: {notices:?}", case["id"]);
        }
    }
}

/// 🧾️ Portable QC export cases preserve report JSON and never edit the document.
#[test]
fn export_qc_report_matches_the_portable_download_contract() {
    use semio_plugin::{ArtifactView, ConfigView, Effect, HistoryView, NoConfig};
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️cases/🔣️.json")).expect("QC export cases");
    for case in fixture["cases"].as_array().expect("cases") {
        let mut scene = RemodelingSnapshot::default();
        scene.results.qc = if case["report"].is_null() { None } else { Some(serde_json::from_value(case["report"].clone()).expect("QC report")) };
        let before = scene.clone();
        let history = HistoryView::empty();
        let doc = ArtifactView::new(&scene, &history);
        let emit = export_qc_report::handle(&export_qc_report::ExportQcReport {}, &doc, &ConfigView { snapshot: &NoConfig {}, window: None }).expect("QC export succeeds, including absent reports");
        assert!(emit.artifact_mutations.is_empty());
        assert!(emit.config_mutations.is_empty());
        assert!(emit.window_config_mutations.is_empty());
        assert!(emit.draft_mutations.is_empty());
        assert_eq!(scene, before);
        assert_eq!(emit.effects.len(), case["effects"].as_u64().expect("effect count") as usize, "{}", case["id"]);
        if let [Effect::DownloadMediaExport { filename, mime_type, data, encoding }] = emit.effects.as_slice() {
            assert_eq!(filename, fixture["filename"].as_str().expect("filename"));
            assert_eq!(mime_type, fixture["mimeType"].as_str().expect("MIME"));
            assert!(encoding.is_none());
            let expected = serde_json::to_string(scene.results.qc.as_ref().expect("source report")).expect("encoded report");
            let expected: serde_json::Value = serde_json::from_str(&expected).expect("serialized report JSON");
            assert_eq!(serde_json::from_str::<serde_json::Value>(data).expect("downloaded JSON"), expected);
        } else {
            assert_eq!(case["effects"], 0);
        }
    }
}
