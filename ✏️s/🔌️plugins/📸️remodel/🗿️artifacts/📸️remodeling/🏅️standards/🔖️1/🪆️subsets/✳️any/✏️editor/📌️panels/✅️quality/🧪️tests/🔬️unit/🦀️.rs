use semio_s_artifact_remodel_remodeling_panels::editor::remodeling::panels::quality::*;
use crate::editor::remodeling::unit_tests::context::{app, render as render_body};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::terminology::RemodelingLabels;

#[semio_framework_async_macros::async_test]
async fn a_document_without_a_report_renders_the_empty_state() {
    let mut app = app().await;
    assert!(render_body(&mut app, REMODELING_PLAY_BODY_QC).await.contains("No quality report yet"));
}

#[test]
fn the_filled_share_is_reported_in_both_languages_and_warns_from_ten_percent() {
    let (english, none) = filled_area(0.099, &RemodelingLabels::NATIVE_EN);
    assert_eq!((english.as_str(), none), ("Filled area (never observed): 9 %", None));
    let (german, warning) = filled_area(0.1, &RemodelingLabels::NATIVE_DE);
    assert_eq!(german, "Ergänzte Fläche (nie beobachtet): 10 %");
    assert!(warning.is_some_and(|warning| warning.contains("neutralgrau")));
}

/// 📝️ Everything a built tree says, nested rows included.
fn described(node: &semio_plugin::BuiltNode) -> String {
    node.children.iter().fold(format!("{node:?}"), |text, child| text + &described(child))
}
/// ⚖️ Truth values, warnings and the export row read in the language of the view.
#[test]
fn the_report_reads_in_both_languages_and_the_export_row_needs_a_report() {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️cases/🔣️.json")).expect("quality cases");
    let mut scene = RemodelingSnapshot::default();
    let empty = scene.clone();
    scene.results.qc = Some(serde_json::from_value(fixture["report"].clone()).expect("QC report"));
    for case in fixture["languages"].as_array().expect("languages") {
        let (labels, locale) = if case["locale"] == "de" { (&RemodelingLabels::NATIVE_DE, semio_plugin::Locale::De) } else { (&RemodelingLabels::NATIVE_EN, semio_plugin::Locale::En) };
        let text = |scene: &RemodelingSnapshot| {
            let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
            described(&render(scene, labels, locale, &semio_plugin::TreeWindows::unhosted()).expect("quality tree"))
        };
        let (reported, missing) = (text(&scene), text(&empty));
        let expected = ["watertight", "closedFallback", "export"].iter().map(|key| &case[*key]).chain(case["warnings"].as_array().expect("warnings"));
        for value in expected {
            assert!(reported.contains(value.as_str().expect("text")), "{}: {value} in {reported}", case["locale"]);
        }
        let reason = case["missing"].as_str().expect("reason");
        assert!(missing.contains(reason) && !reported.contains(reason), "{}: {missing}", case["locale"]);
    }
}
