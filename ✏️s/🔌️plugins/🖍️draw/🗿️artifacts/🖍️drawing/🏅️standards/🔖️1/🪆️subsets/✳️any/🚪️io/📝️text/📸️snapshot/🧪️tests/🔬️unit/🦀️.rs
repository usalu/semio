#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::io::text::snapshot::*;
use semio_s_artifact_draw_drawing_model::{create_drawing_boolean_layer, create_drawing_image_layer, create_drawing_shape_layer_rect, create_drawing_trace_layer, default_layer_base, layer_id};
use semio_s_artifact_draw_drawing_model::default_drawing_document;
use semio_s_artifact_draw_drawing_model::create_drawing_path_layer;
use semio_s_artifact_draw_drawing_model::{DrawingArtboard, DrawingCircle, DrawingEllipse, DrawingGroupBody, DrawingImageAsset, DrawingLayerNode, DrawingLine, DrawingPolygon, DrawingShapeBody, DrawingTextBody, FillStyle, GradientStop, PathSegment, StrokeStyle, DRAWING_DOCUMENT_SCHEMA};
use pack::snapshot::ArtifactDsl;

fn representative_drawing_document() -> DrawingSnapshot {
    let mut assets = semio_framework_value::paged::PagedMap::default();
    assets.insert("src-1", semio_s_artifact_draw_drawing_model::picture_pixels::picture_of(8,8,vec![[0,0,0,0];64]).unwrap());

    let mut rect_shape = create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Rect")).to_string().into()).expect("nonempty authored identity"), "Rect");
    if let DrawingLayerNode::Shape(shape) = &mut rect_shape {
        shape.base.attributes.fill = Some(FillStyle::LinearGradient { x1: 0.0, y1: 0.0, x2: 10.0, y2: 10.0, stops: vec![GradientStop { offset: 0.0, color: [1.0, 0.0, 0.0, 1.0] }, GradientStop { offset: 1.0, color: [0.0, 0.0, 1.0, 1.0] }].into() });
        shape.base.attributes.stroke = Some(StrokeStyle { color: [0.0, 0.0, 0.0, 1.0], width: 1.5, cap: semio_s_artifact_draw_drawing_model::stroke::StrokeCap::Round, join: semio_s_artifact_draw_drawing_model::stroke::StrokeJoin::Round, dash: Some(vec![2.0, 4.0].into()), miter_limit: None, dash_offset: None, align: None, start_arrow: None, end_arrow: None, paint: None });
    }
    let rect_id = layer_id(&rect_shape).clone();

    let line_shape = DrawingLayerNode::Shape(DrawingShapeBody { base: default_layer_base(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Line")).to_string().into()).expect("nonempty authored identity"), "Line"), shape_kind: "line".into(), rect: None, ellipse: None, circle: None, line: Some(DrawingLine { x1: 0.0, y1: 0.0, x2: 5.0, y2: 5.0 }), polygon: None });
    let line_id = layer_id(&line_shape).clone();

    let polygon_shape = DrawingLayerNode::Shape(DrawingShapeBody {
        base: default_layer_base(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Polygon")).to_string().into()).expect("nonempty authored identity"), "Polygon"),
        shape_kind: "polygon".into(),
        rect: None,
        ellipse: None,
        circle: None,
        line: None,
        polygon: Some(DrawingPolygon { points: vec![[0.0, 0.0], [1.0, 0.0], [0.5, 1.0]].into() }),
    });

    let mut radial_circle = DrawingShapeBody { base: default_layer_base(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("RadialCircle")).to_string().into()).expect("nonempty authored identity"), "RadialCircle"), shape_kind: "circle".into(), rect: None, ellipse: None, circle: Some(DrawingCircle { cx: 1.0, cy: 2.0, r: 3.0 }), line: None, polygon: None };
    radial_circle.base.attributes.fill = Some(FillStyle::RadialGradient { cx: 1.0, cy: 2.0, r: 3.0, stops: vec![GradientStop { offset: 0.0, color: [1.0, 1.0, 1.0, 1.0] }, GradientStop { offset: 1.0, color: [0.0, 0.0, 0.0, 0.0] }].into() });
    let radial_circle = DrawingLayerNode::Shape(radial_circle);

    let path_layer = create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Path")).to_string().into()).expect("nonempty authored identity"), 
        "Path",
        vec![
            PathSegment::Move { to: [0.0, 0.0] },
            PathSegment::Line { to: [1.0, 0.0] },
            PathSegment::Quad { ctrl: [1.0, 1.0], to: [2.0, 1.0] },
            PathSegment::Cubic { ctrl1: [2.0, 2.0], ctrl2: [3.0, 2.0], to: [3.0, 3.0] },
            PathSegment::Arc { rx: 2.0, ry: 2.0, rotation: 0.0, large_arc: false, sweep: true, to: [1.0, -1.0] },
            PathSegment::Close,
        ].into(),
    );

    let text_layer = DrawingLayerNode::Text(DrawingTextBody { base: default_layer_base(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Label")).to_string().into()).expect("nonempty authored identity"), "Label"), x: 4.0, y: 5.0, content: "semio \"drawing\"\ndsl".into(), size: 12.0, font_family: semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily::Anta, typography: None, path: None });
    let image_layer = create_drawing_image_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Image")).to_string().into()).expect("nonempty authored identity"), "Image", "src-1");
    let trace_layer = create_drawing_trace_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Trace")).to_string().into()).expect("nonempty authored identity"), "Trace", "src-1");
    let boolean_layer = create_drawing_boolean_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Boolean")).to_string().into()).expect("nonempty authored identity"), "Boolean", "xor", [rect_id, line_id].into_iter().collect());

    let ellipse_shape =
        DrawingLayerNode::Shape(DrawingShapeBody { base: default_layer_base(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Ellipse")).to_string().into()).expect("nonempty authored identity"), "Ellipse"), shape_kind: "ellipse".into(), rect: None, ellipse: Some(DrawingEllipse { cx: 1.0, cy: 2.0, rx: 3.0, ry: 4.0 }), circle: None, line: None, polygon: None });
    let group_layer = DrawingLayerNode::Group(DrawingGroupBody { isolation:false, base: default_layer_base(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Group \"nested\"")).to_string().into()).expect("nonempty authored identity"), "Group \"nested\""), children: vec![ellipse_shape, radial_circle].into() });

    DrawingSnapshot {
        schema: DRAWING_DOCUMENT_SCHEMA.into(),
        id: "dsl-fixture".into(),
        title: Some("DSL Fixture \"Quotes\" \\ backslash".into()),
        layers: vec![rect_shape, line_shape, polygon_shape, path_layer, text_layer, image_layer, trace_layer, boolean_layer, group_layer].into(),
        assets,
        artboard: Some(DrawingArtboard { width: 640.0, height: 480.0 }),
    }
}

#[semio_framework_async_macros::async_test]
async fn dsl_round_trips_representative_document() {
    semio_os_store_test_support::assert_dsl_round_trip(&representative_drawing_document());
}

#[semio_framework_async_macros::async_test]
async fn dsl_round_trips_document_without_assets_or_artboard() {
    let mut doc = default_drawing_document("no-extras", None);
    doc.assets = Default::default();
    doc.artboard = None;
    doc.title = None;
    semio_os_store_test_support::assert_dsl_round_trip(&doc);
}

#[semio_framework_async_macros::async_test]
async fn dsl_round_trips_semio_example_fixture() {
    let doc = parse_dsl(semio_s_artifact_draw_drawing_examples::demo::PRIMARY_TEXT).expect("semio example fixture parses");
    assert_eq!(doc.id, "semio");
    assert!(doc.title.as_ref().is_some_and(|title| title.eq_str("Semio Emblem")));
    assert_eq!(doc.layers.len(), 1);
    semio_os_store_test_support::assert_dsl_round_trip(&doc);
}

#[semio_framework_async_macros::async_test]
async fn dsl_rejects_invalid_stroke_caps_and_joins() {
    for cap in ["butt", "round", "square"] {
        let source = semio_s_artifact_draw_drawing_examples::demo::PRIMARY_TEXT.replace("cap=butt", &format!("cap={cap}"));
        assert!(parse_dsl(&source).is_ok(), "{cap}");
    }
    for (from, to) in [("cap=butt", "cap=miter"), ("cap=butt", "cap=Round"), ("join=miter", "join=butt")] {
        assert!(parse_dsl(&semio_s_artifact_draw_drawing_examples::demo::PRIMARY_TEXT.replace(from, to)).is_err(), "{to}");
    }
}

#[semio_framework_async_macros::async_test]
async fn drawing_document_parse_dsl_reports_error_for_unknown_layer_kind() {
    let unknown_layer = DrawingSnapshot::parse_dsl("schema=\"drawing.document\" id=\"test\"\nlayers {\n  weird id=\"layer-1\"\n}\n");
    assert!(unknown_layer.is_err(), "an unrecognized layer keyword must fail to parse");
}
