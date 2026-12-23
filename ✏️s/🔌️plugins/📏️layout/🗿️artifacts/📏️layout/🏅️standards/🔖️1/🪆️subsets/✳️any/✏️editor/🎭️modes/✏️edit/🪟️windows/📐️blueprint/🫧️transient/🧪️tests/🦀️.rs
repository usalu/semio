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
fn a_refused_card_is_reported_with_its_own_text_in_both_languages_and_stays_readable_without_one() {
    let report = LayoutExportReport::of([("layout.export.card-refused.card.unknown-kind".to_owned(), "frame-1".to_owned()), ("layout.export.card-refused.later.code".to_owned(), "frame-2".to_owned())])
        .unwrap()
        .explained(|card| (card == "frame-1").then(|| ("Unknown card kind x".to_owned(), "Unbekannte Kartenart x".to_owned())));
    assert_eq!(report.lines(semio_plugin::Locale::En)[1..], ["Card could not be drawn, exported as a grey cross: frame-1 – Unknown card kind x", "Card could not be drawn, exported as a grey cross: frame-2 – reason code later.code"]);
    assert_eq!(report.lines(semio_plugin::Locale::De)[1..], ["Karte konnte nicht gezeichnet werden, als graues Kreuz exportiert: frame-1 – Unbekannte Kartenart x", "Karte konnte nicht gezeichnet werden, als graues Kreuz exportiert: frame-2 – Fehlercode later.code"]);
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
