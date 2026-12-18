use super::*;
use semio_s_artifact_fem_2d_editor_results_window::editor::fem2d::modes::edit::windows::results;
use semio_plugin::HistoryView;
use semio_plugin::ViewModel;
use semio_plugin::ViewWindowInstance;

#[test]
fn result_source_fixture_checks_both_selection_orders() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("result-source-cases.json")).unwrap();
    for row in rows {
        let mode = row["mode"].as_str().unwrap();
        let source = row["source"].as_str().map(|kind| semio_s_fem_analyses_model::encode_result_source_parts(kind, "example").unwrap());
        let mut config = results::config::Fem2dResultsWindowConfig::default();
        apply_field(&mut config, "mode", mode).unwrap();
        if let Some(source) = &source { apply_field(&mut config, "sourceId", source).unwrap(); }
        assert_eq!(config.validate_result_source().is_ok(), row["valid"].as_bool().unwrap(), "{row}");
        if source.is_some() && mode == "buckling" {
            let mut switched = results::config::Fem2dResultsWindowConfig::default();
            apply_field(&mut switched, "sourceId", source.as_deref().unwrap()).unwrap();
            apply_field(&mut switched, "mode", mode).unwrap();
            assert!(switched.validate_result_source().is_ok(), "switching mode clears an incompatible combination");
            assert_eq!(switched.result_source_id.is_none(), !row["valid"].as_bool().unwrap());
        }
    }
}

fn results_view() -> ViewModel {
    ViewModel {
        window_id: Some("results-left".into()),
        window_instances: vec![ViewWindowInstance { id: "results-left".into(), window_kind_id: results::WINDOW_KIND_ID.into() }],
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    }
}

/// 👁️ LAW: the result display is WINDOW state — it publishes into the addressed window's own
/// configuration partition and never into the document.
#[semio_framework_async_macros::async_test]
async fn set_result_display_is_config_only() {
    let snapshot = semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshotRetiring::new(semio_s_artifact_fem_2d_model::standards::v1::subsets::any::io::text::snapshot::default_fem2d_snapshot().expect("bundled demo loads"));
    let history = HistoryView::empty();
    let doc = ArtifactView::new(&*snapshot, &history);
    let config = NoConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let emit = handle_window(&SetResultDisplay { source_id: Some(semio_s_fem_analyses_model::encode_result_source_parts("loadCase", "dead").unwrap()), mode: "modal".into(), mode_index: 1, contour_scalar: None, field: None, value: None, window_id: None }, &cfg, &results_view()).expect("the addressed results window accepts a display change");
    assert!(emit.artifact_mutations.is_empty(), "setResultDisplay must not emit a document VCS operation");
    assert_eq!(emit.window_config_mutations.iter().map(semio_plugin::WindowConfigMutation::window_id).collect::<Vec<_>>(), ["results-left"]);
    assert!(handle(&SetResultDisplay { source_id: None, mode: "static".into(), mode_index: 0, contour_scalar: None, field: None, value: None, window_id: None }, &doc, &cfg).is_err(), "without a window there is nothing to address");
}

/// 🎛️ LAW: the `{field, value}` vocabulary a persistent panel select speaks changes ONE field and
/// leaves the rest of the window's display state alone.
#[semio_framework_async_macros::async_test]
async fn set_result_display_applies_one_named_field() {
    let config = NoConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let apply = |field: &str, value: &str| {
        let mut next = results::config::current(&cfg);
        apply_field(&mut next, field, value).map(|()| next)
    };
    let source = semio_s_fem_analyses_model::encode_result_source_parts("loadCase", "dead").unwrap();
    assert_eq!(apply("sourceId", &source).expect("source").result_source_id.as_deref(), Some(source.as_str()));
    assert!(apply("sourceId", "dead").is_err(), "untyped source names cannot collapse physical namespaces");
    assert_eq!(apply("sourceId", "").expect("cleared source").result_source_id, None);
    assert_eq!(apply("mode", "buckling").expect("mode").result_mode, semio_s_fem_app_surface::ResultMode::Buckling);
    assert_eq!(apply("modeIndex", "2").expect("index").result_mode_index, 1, "the number control enters the 1-based mode number");
    assert_eq!(apply("modeIndex", "0").expect("below the first mode").result_mode_index, 0, "a number below 1 clamps to the first mode");
    assert_eq!(apply("modeIndex", "3.0").expect("a number control's own spelling").result_mode_index, 2);
    assert_eq!(apply("contourScalar", "principal1").expect("contour scalar").contour_scalar, semio_s_fem_app_surface::ContourScalar::Principal1);
    assert_eq!(apply("contourScalar", "principalAngle").expect("contour scalar").contour_scalar, semio_s_fem_app_surface::ContourScalar::PrincipalAngle);
    assert!(apply("contourScalar", "sxx").is_err(), "an unknown contour scalar is refused");
    assert!(apply("harmonic", "1").is_err(), "an unknown field is refused");
    assert!(apply("mode", "harmonic").is_err(), "an unknown mode is refused");
    assert!(apply("modeIndex", "second").is_err(), "an unparseable index is refused");
}

/// 🪞️ LAW: a panel control used while another pane holds focus still lands in the results window, keeps what the panel last showed (so the Mode select reads Modal, not Static) and publishes only the field it named.
#[semio_framework_async_macros::async_test]
async fn set_result_display_from_an_unfocused_panel_is_remembered_and_sparse() {
    let config = NoConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let view = ViewModel {
        window_id: Some("results-shadow".into()),
        window_instances: vec![ViewWindowInstance { id: "results-shadow".into(), window_kind_id: results::WINDOW_KIND_ID.into() }],
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let pick = |field: &str, value: &str| SetResultDisplay { source_id: None, mode: String::new(), mode_index: 0, contour_scalar: None, field: Some(field.into()), value: Some(value.into()), window_id: Some("results-shadow".into()) };
    handle_window(&pick("mode", "modal"), &cfg, &view).expect("mode");
    assert_eq!(results::config::remembered("results-shadow").expect("remembered").result_mode, semio_s_fem_app_surface::ResultMode::Modal);
    handle_window(&pick("modeIndex", "2"), &cfg, &view).expect("index");
    let remembered = results::config::remembered("results-shadow").expect("remembered");
    assert_eq!((remembered.result_mode, remembered.result_mode_index), (semio_s_fem_app_surface::ResultMode::Modal, 1), "a later field keeps the earlier one");
    let sparse = results::config::addressed_fields("results-shadow", &remembered, Some("mode"), false);
    assert_eq!(sparse.window_id(), "results-shadow");
}

#[test]
fn whole_display_contour_is_optional_and_validated() {
    let config = NoConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let view = ViewModel {
        window_id: Some("results-contour-command".into()),
        window_instances: vec![ViewWindowInstance { id: "results-contour-command".into(), window_kind_id: results::WINDOW_KIND_ID.into() }],
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let mut payload = SetResultDisplay { source_id: None, mode: "static".into(), mode_index: 0, contour_scalar: Some("maxShear".into()), field: None, value: None, window_id: None };
    let emit = handle_window(&payload, &cfg, &view).expect("valid contour");
    assert_eq!(emit.window_config_mutations.len(), 1);
    assert_eq!(results::config::remembered("results-contour-command").unwrap().contour_scalar, semio_s_fem_app_surface::ContourScalar::MaxShear);
    payload.contour_scalar = None;
    handle_window(&payload, &cfg, &view).expect("omitted contour");
    assert_eq!(results::config::remembered("results-contour-command").unwrap().contour_scalar, semio_s_fem_app_surface::ContourScalar::MaxShear);
    payload.contour_scalar = Some("sxx".into());
    assert!(handle_window(&payload, &cfg, &view).is_err());
}
