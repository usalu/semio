#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::io::binary::snapshot::*;
use semio_s_artifact_draw_drawing_model::io::text::snapshot as dsl;
use semio_s_artifact_draw_drawing_model::{create_drawing_boolean_layer, create_drawing_image_layer, create_drawing_shape_layer_rect, create_drawing_trace_layer, default_layer_base, layer_id};
use semio_s_artifact_draw_drawing_model::default_drawing_document;
use semio_s_artifact_draw_drawing_model::create_drawing_path_layer;
use semio_s_artifact_draw_drawing_model::{DrawingArtboard, DrawingCircle, DrawingEllipse, DrawingGroupBody, DrawingImageAsset, DrawingLayerNode, DrawingLine, DrawingPolygon, DrawingShapeBody, DrawingTextBody, FillStyle, GradientStop, PathSegment, StrokeStyle, DRAWING_DOCUMENT_SCHEMA};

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
async fn pack_round_trips_and_agrees_with_dsl() {
    let document = dsl::parse_dsl(semio_s_artifact_draw_drawing_examples::demo::PRIMARY_TEXT).expect("parse semio example");
    semio_os_store_test_support::assert_dsl_pack_equivalence(&document);
    let bytes = encode(&document);
    assert_eq!(decode(&bytes).expect("decode"), document);
}

#[semio_framework_async_macros::async_test]
async fn pack_round_trips_representative_document() {
    semio_os_store_test_support::assert_dsl_pack_equivalence(&representative_drawing_document());
}

#[semio_framework_async_macros::async_test]
async fn pack_round_trips_document_without_assets_or_artboard() {
    let mut doc = default_drawing_document("no-extras", None);
    doc.assets = Default::default();
    doc.artboard = None;
    doc.title = None;
    semio_os_store_test_support::assert_dsl_pack_equivalence(&doc);
}

//#region 🔖️CommandEnvelopeTests
/// 🎫️ CW7 command-envelope law (`POLICY_COMMAND_ENVELOPE_COMPLETENESS_ALLOWLIST`): proves
/// `DrawingMutation`'s `Edit` round-trips through `protocol::MutationEnvelope`s beside this file's
/// existing pack round-trip laws.
#[semio_framework_async_macros::async_test]
async fn command_envelope_round_trip_holds_for_an_applied_operation() {
    use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
    use protocol::{ArtifactId, Edit, SchemaId};

    let initial = default_drawing_document("doc-text-test", None);
    let envelope = store::os_store::document_materialize::create_document_envelope::<DrawingSnapshot, DrawingMutation>(DRAWING_DOCUMENT_SCHEMA, "doc-text-test", initial, None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let mut doc_store = store::ArtifactStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(envelope, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.expect("valid artifact store fixture");
    doc_store.install_document_store_owners_exact(::semio_os_kernel::os_store::document_store_owners::funded_bounded_artifact_store_owners().expect("funded bounded document owners"));
    let layer = create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Added Rect")).to_string().into()).expect("nonempty authored identity"), "Added Rect");
    let layer_id_value = layer_id(&layer).to_string();
    doc_store.dispatch(store::os_store::store_schema::ArtifactCommand::Apply { mutations: vec![semio_s_artifact_draw_drawing_structure::create_layer::mutation::create_layer(None, None, layer)], transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("apply add layer");
    doc_store.dispatch(store::os_store::store_schema::ArtifactCommand::Apply { mutations: vec![semio_s_artifact_draw_drawing_style::set_layer_opacity::mutation::set_layer_opacity(layer_id_value.into(), 0.5)], transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("apply set opacity");
    let edit: &Edit<DrawingMutation> = doc_store.envelope().vcs.edits.last().expect("dispatch must have recorded an edit");
    semio_os_store_test_support::assert_command_envelope_round_trip::<DrawingSnapshot, DrawingMutation>(edit, &ArtifactId(doc_store.envelope().id.clone()), &SchemaId(doc_store.envelope().schema.clone())).await;
    semio_os_store_test_support::close_plain_test_store(&mut doc_store);
}
//#endregion 🔖️CommandEnvelopeTests
