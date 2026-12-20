use semio_s_artifact_procedural_2d_preview_eval::{attached_preview_windows, PreviewEvalTarget};
use semio_plugin::ViewModel;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/⏯️preview-eval-run.json")).expect("the preview evaluation run fixture parses")
}

fn text(value: &serde_json::Value) -> &str {
    value.as_str().unwrap_or_else(|| panic!("fixture text expected, found {value}"))
}

fn target_of(value: &serde_json::Value) -> PreviewEvalTarget {
    match text(value) {
        "document" => PreviewEvalTarget::Document,
        "generation" => PreviewEvalTarget::Generation,
        other => panic!("unknown target {other}"),
    }
}

/// ⚖️ LAW: every `targets` row — the edit preview evaluates the document session, the generate preview a
/// generation session of its own, and no other window kind evaluates anything.
#[test]
fn every_target_row_names_the_session_its_window_kind_evaluates() {
    use semio_plugin::ViewWindowInstance;
    for row in fixture()["targets"]["rows"].as_array().unwrap() {
        let kind = text(&row["kind"]);
        let expected = (!row["target"].is_null()).then(|| target_of(&row["target"]));
        assert_eq!(semio_s_artifact_procedural_2d_editor_commands::flow_eval_tick::generation2d_preview_target(kind), expected, "{kind}");
        let view = ViewModel { window_instances: vec![ViewWindowInstance { id: "w".into(), window_kind_id: kind.into() }], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
        assert_eq!(semio_s_artifact_procedural_2d_editor_commands::flow_eval_tick::generation2d_preview_windows(Some(&view)).iter().map(|(_, _, target)| *target).collect::<Vec<_>>(), expected.into_iter().collect::<Vec<_>>(), "{kind}: roster");
    }
    assert!(attached_preview_windows(None, &[("generation2d-preview", PreviewEvalTarget::Document)]).is_empty(), "no roster before the first surface");
}
