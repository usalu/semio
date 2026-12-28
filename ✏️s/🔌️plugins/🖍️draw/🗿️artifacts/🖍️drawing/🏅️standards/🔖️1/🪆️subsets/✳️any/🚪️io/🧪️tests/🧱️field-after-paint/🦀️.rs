//! 🧱️ A field declared after a `statements` field such as a stroke's `paint` is written before it and read back.
use semio_s_artifact_draw_drawing_model::FillStyle;

#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord)]
struct Painted {
    #[dsl(statements)]
    paint: Option<FillStyle>,
    after: Option<f64>,
}

fn round_trip(value: &Painted) -> String {
    let text = semio_framework_dsl_record::print(&value.__dsl_to_record(), &Painted::__dsl_spec(), semio_framework_dsl_record::JoinMode::Document);
    let options = semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Document };
    let record = semio_framework_dsl_record::parse(&text, &Painted::__dsl_spec(), &options).unwrap();
    assert_eq!(&Painted::__dsl_from_record(&record).unwrap(), value, "{text}");
    text
}

#[test]
fn a_field_after_paint_is_written_first_and_read_back() {
    let gradient = serde_json::json!({ "kind": "linearGradient", "x1": 0.0, "y1": 0.0, "x2": 1.0, "y2": 1.0, "stops": [{ "offset": 0.0, "color": [1.0, 0.0, 0.0, 1.0] }, { "offset": 1.0, "color": [0.0, 0.0, 1.0, 1.0] }] });
    for paint in [FillStyle::Solid { color: [1.0, 0.0, 0.0, 1.0] }, serde_json::from_value(gradient).unwrap()] {
        assert!(round_trip(&Painted { paint: Some(paint), after: Some(2.0) }).trim_start().starts_with("after"));
    }
    round_trip(&Painted { paint: None, after: Some(2.0) });
    round_trip(&Painted { paint: Some(FillStyle::Solid { color: [0.0, 0.0, 0.0, 1.0] }), after: None });
}
