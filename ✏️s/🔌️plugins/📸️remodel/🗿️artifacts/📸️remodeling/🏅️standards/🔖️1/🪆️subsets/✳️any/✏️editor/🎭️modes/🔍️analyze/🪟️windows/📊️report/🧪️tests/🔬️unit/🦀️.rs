use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::analyze::windows::report::*;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::default_remodeling_scene;
use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::set_report_table::SetReportTable;
use crate::editor::remodeling::unit_tests::context::{app, dispatch, render_in_window};
use semio_s_artifact_remodel_remodeling_editor::editor::remodeling::RemodelingCommand;
use semio_ui_locale::AppLabels as _;

#[semio_framework_async_macros::async_test]
async fn every_dataset_name_yields_its_own_column_set_and_unknown_falls_back_to_frames() {
    let scene = default_remodeling_scene();
    for (table, marker) in [("cameras", "RMS (px)"), ("tracks", "Mean speed (units/s)"), ("gcps", "Observations"), ("qcStages", "Value"), ("nonsense", "Timestamp (ms)")] {
        let config = semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::analyze::windows::report::config::RemodelingReportWindowConfig { report_table: table.into() };
        let node = render(&scene, &config, &Default::default(), semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::terminology::RemodelingLabels::labels(semio_plugin::Locale::En, semio_ui_locale::Terminology::Native), semio_plugin::Locale::En).expect("report surface");
        let columns = semio_plugin::artifact_app_laws::built_surface_scene::<semio_plugin::TableScene>(&node).expect("report scene").columns_json;
        assert!(columns.contains(marker), "table {table} must expose {marker}: {columns}");
    }
}

#[semio_framework_async_macros::async_test]
async fn switching_the_selected_table_changes_the_rendered_columns() {
    let mut app = app().await;
    dispatch(&mut app, RemodelingCommand::SetReportTable(SetReportTable { table: "gcps".into() })).await;
    let scene: semio_plugin::TableScene = semio_plugin::artifact_app_laws::decode_fixture_scene_with_lanes(&render_in_window(&mut app, REMODELING_PLAY_BODY_REPORT, REMODELING_PLAY_WINDOW_REPORT).await).expect("the report window renders a table scene");
    assert!(scene.columns_json.contains("Observations"), "the gcps table carries its Observations column: {}", scene.columns_json);
}

#[test]
fn the_speed_column_names_metres_only_for_a_metric_reconstruction() {
    use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::terminology::RemodelingLabels;
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::QcReportSnapshot;
    use semio_ui_locale::{AppLabels, Locale, Terminology};
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧰️kit/🛤️motion-paths/🧪️tests/🧫️fixtures/🔣️.json")).expect("fixture");
    let config = semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::analyze::windows::report::config::RemodelingReportWindowConfig { report_table: "tracks".into() };
    for case in fixture["units"].as_array().expect("unit cases") {
        let locale = Locale::from_language_tag(case["locale"].as_str().unwrap()).unwrap();
        let mut scene = default_remodeling_scene();
        scene.results.qc = Some(QcReportSnapshot { gcp_checkpoint_rmse: case["checkpointRmse"].as_f64().map(|value| value as _), ..Default::default() });
        let node = render(&scene, &config, &Default::default(), RemodelingLabels::labels(locale, Terminology::Native), locale).expect("report surface");
        let columns = semio_plugin::artifact_app_laws::built_surface_scene::<semio_plugin::TableScene>(&node).expect("report scene").columns_json;
        assert!(columns.contains(&format!("({})", case["unit"].as_str().unwrap())), "{case}: {columns}");
    }
}

/// ✅️ Plain names, units and rounded values in both languages, and what will appear while there is no report.
#[test]
fn the_quality_table_names_and_rounds_every_figure_and_explains_an_empty_report() {
    use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::terminology::RemodelingLabels;
    use semio_ui_locale::{AppLabels, Locale, Terminology};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("quality table vector");
    let config = semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::analyze::windows::report::config::RemodelingReportWindowConfig { report_table: "qcStages".into() };
    let mut scene = default_remodeling_scene();
    for case in fixture["languages"].as_array().expect("languages") {
        let locale = Locale::from_language_tag(case["locale"].as_str().unwrap()).unwrap();
        let table = |scene: &_| {
            let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
            let node = render(scene, &config, &Default::default(), RemodelingLabels::labels(locale, Terminology::Native), locale).expect("report surface");
            let surface = semio_plugin::artifact_app_laws::built_surface_scene::<semio_plugin::TableScene>(&node).expect("report scene");
            let columns: serde_json::Value = serde_json::from_str(&surface.columns_json).expect("columns");
            let rows: serde_json::Value = serde_json::from_str(&surface.rows_json).expect("rows");
            let columns: Vec<serde_json::Value> = columns.as_array().expect("columns").iter().map(|column| column["label"].clone()).collect();
            let rows: Vec<serde_json::Value> = rows.as_array().expect("rows").iter().map(|row| serde_json::json!([row["check"], row["value"]])).collect();
            (serde_json::Value::from(columns), serde_json::Value::from(rows))
        };
        scene.results.qc = None;
        assert_eq!(table(&scene).1, serde_json::json!([case["empty"]]), "{}", case["locale"]);
        scene.results.qc = Some(serde_json::from_value(fixture["report"].clone()).expect("QC report"));
        assert_eq!(table(&scene), (case["columns"].clone(), case["rows"].clone()), "{}", case["locale"]);
    }
}

/// 🗣️ No column of the frame table stays English in the German view.
#[test]
fn the_frame_table_names_its_columns_in_the_language_of_the_view() {
    use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::terminology::RemodelingLabels;
    use semio_ui_locale::{AppLabels, Locale, Terminology};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("report vector");
    let config = semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::analyze::windows::report::config::RemodelingReportWindowConfig { report_table: "frames".into() };
    for case in fixture["languages"].as_array().expect("languages") {
        let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let locale = Locale::from_language_tag(case["locale"].as_str().unwrap()).unwrap();
        let node = render(&default_remodeling_scene(), &config, &Default::default(), RemodelingLabels::labels(locale, Terminology::Native), locale).expect("report surface");
        let columns: serde_json::Value = serde_json::from_str(&semio_plugin::artifact_app_laws::built_surface_scene::<semio_plugin::TableScene>(&node).expect("report scene").columns_json).expect("columns");
        let columns: Vec<serde_json::Value> = columns.as_array().expect("columns").iter().map(|column| column["label"].clone()).collect();
        assert_eq!(serde_json::Value::from(columns), case["frameColumns"], "{}", case["locale"]);
    }
}

/// ⚠️ The quality table words each warning code in the language of the view.
#[test]
fn the_quality_table_words_its_warnings_in_both_languages() {
    use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::terminology::RemodelingLabels;
    use semio_ui_locale::{AppLabels, Locale, Terminology};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../📌️panels/✅️quality/🧪️tests/🧫️cases/🔣️.json")).expect("quality cases");
    let config = semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::analyze::windows::report::config::RemodelingReportWindowConfig { report_table: "qcStages".into() };
    let mut scene = default_remodeling_scene();
    scene.results.qc = Some(serde_json::from_value(fixture["report"].clone()).expect("QC report"));
    for case in fixture["languages"].as_array().expect("languages") {
        let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let locale = Locale::from_language_tag(case["locale"].as_str().unwrap()).unwrap();
        let node = render(&scene, &config, &Default::default(), RemodelingLabels::labels(locale, Terminology::Native), locale).expect("report surface");
        let rows = semio_plugin::artifact_app_laws::built_surface_scene::<semio_plugin::TableScene>(&node).expect("report scene").rows_json;
        for warning in case["warnings"].as_array().expect("warnings") {
            assert!(rows.contains(warning.as_str().expect("text")), "{}: {warning} in {rows}", case["locale"]);
        }
    }
}
