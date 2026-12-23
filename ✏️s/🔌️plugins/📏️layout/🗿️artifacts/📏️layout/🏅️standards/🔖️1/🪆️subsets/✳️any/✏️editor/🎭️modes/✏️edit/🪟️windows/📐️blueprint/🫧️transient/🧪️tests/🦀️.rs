use super::*;

#[test]
fn losses_group_by_code_and_a_clean_export_has_no_report() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️report.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let losses = case["losses"].as_array().unwrap().iter().map(|row| (row[0].as_str().unwrap().to_owned(), row[1].as_str().unwrap().to_owned()));
        let report = LayoutExportReport::of(losses);
        let expected = (!case["report"].is_null()).then(|| semio_framework_pack_json::from_json_str::<LayoutExportReport>(&case["report"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
        assert_eq!(report, expected, "{}", case["name"]);
        for locale in [semio_plugin::Locale::En, semio_plugin::Locale::De] {
            assert_eq!(report.as_ref().map_or(0, |report| report.lines(locale).len()), report.as_ref().map_or(0, |report| 1 + report.losses.len() + usize::from(report.more > 0)));
        }
    }
}

#[test]
fn a_report_is_drawn_fixed_to_the_blueprint_viewport() {
    use crate::canvas::{canvas_layers, CanvasWindow};
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let config = crate::modes::edit::windows::blueprint::config::LayoutWindowConfig::default();
    let notice = LayoutExportReport::of([("layout.export.image-dropped".to_owned(), "photo.png".to_owned())]).unwrap().lines(semio_plugin::Locale::De);
    let json = canvas_layers(&document, &Default::default(), &CanvasWindow { notice: &notice, ..config.canvas() }, Some(&LayoutWindowTransient::default()), &Default::default(), "select");
    let layers: serde_json::Value = serde_json::from_str(&json).unwrap();
    let drawn: Vec<_> = layers.as_array().unwrap().iter().filter(|layer| layer["id"].as_str().is_some_and(|id| id.starts_with("layout.notice."))).collect();
    assert_eq!(drawn.iter().map(|layer| layer["text"]["content"].as_str().unwrap()).collect::<Vec<_>>(), notice);
    assert!(drawn.iter().all(|layer| layer["viewportAnchored"] == true && layer["x"].as_f64().unwrap() > 0.0 && layer["y"].as_f64().unwrap() > 0.0), "the notice is fixed inside the viewport");
}
