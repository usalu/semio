use super::{NumberBuffer, NumberKind, RetainedSvgInput, RetainedSvgStroke, RetainedSvgWriter};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, SemioPoint2};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::PathSegment;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioRgba;

#[test]
fn viewport_numbers_match_the_language_neutral_fixture() {
    let fixture = include_str!("../🧪️fixtures/🔣️.json");
    assert!(fixture.contains("\"width\":30,\"height\":20"));
    let canvas = DrawCanvas { width: 30.0, height: 20.0, background: None };
    let translation = SemioPoint2 { x: 5.0, y: 7.0 };
    let mut buffer = NumberBuffer::default();
    buffer.format(&canvas, &translation, None, NumberKind::Transform).unwrap();
    assert_eq!(buffer.source(), "matrix(1,0,0,1,5,7)");
    buffer.format(&canvas, &translation, None, NumberKind::ViewBox).unwrap();
    assert_eq!(buffer.source(), "0 0 30 20");
    buffer.format(&canvas, &translation, None, NumberKind::Width).unwrap();
    assert_eq!(buffer.source(), "30");
    buffer.format(&canvas, &translation, None, NumberKind::Height).unwrap();
    assert_eq!(buffer.source(), "20");
}

#[test]
fn invalid_stroke_width_is_refused_before_any_row() {
    let canvas = DrawCanvas { width: 30.0, height: 20.0, background: None };
    let translation = SemioPoint2 { x: 0.0, y: 0.0 };
    let color = SemioRgba { r: 0.0, g: 0.0, b: 0.0, a: 1.0 };
    let segments = [PathSegment::Close];
    for width in [-1.0, f64::NAN, f64::INFINITY] {
        let input = RetainedSvgInput { canvas: &canvas, layer_id: "x", group_translation: &translation, stroke: Some(RetainedSvgStroke { color: &color, width }), segments: &segments };
        let writer = Box::pin(RetainedSvgWriter::new());
        assert!(writer.as_ref().next_demand(&input, 256).is_err());
    }
}

#[test]
fn unstyled_identity_path_has_no_invented_presentation_attributes() {
    let canvas = DrawCanvas { width: 30.0, height: 20.0, background: None };
    let translation = SemioPoint2 { x: 0.0, y: 0.0 };
    let segments = [PathSegment::Close];
    let input = RetainedSvgInput { canvas: &canvas, layer_id: "x", group_translation: &translation, stroke: None, segments: &segments };
    let mut writer = RetainedSvgWriter::new();
    let mut names = Vec::new();
    for index in 0..6 { writer.attribute_index = index; names.push(writer.attribute_name(&input)); }
    assert_eq!(names, ["d", "id", "viewBox", "width", "height", "xmlns"]);
    writer.attribute_index = 6;
    assert!(writer.attribute_kind(&input).is_none());
}
