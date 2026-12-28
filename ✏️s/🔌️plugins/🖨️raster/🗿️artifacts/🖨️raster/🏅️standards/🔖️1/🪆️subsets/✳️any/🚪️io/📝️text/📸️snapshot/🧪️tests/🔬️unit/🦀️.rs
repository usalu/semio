use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::io::text::snapshot::*;
use semio_s_artifact_raster_raster_model::RasterOwnedMap;
use semio_s_artifact_raster_raster_model::{RasterImageAsset, RasterLayerMask, RasterLayerNode, RasterTransform, RASTER_DOCUMENT_SCHEMA};

/// 📄️ Handcrafted document exercising every layer kind/field, shared with the `pack`/`op`
/// taxonomy nodes' own copies (each node keeps its own private copy, per §7 test isolation).
fn representative_raster_document() -> RasterSnapshot {
    let mut assets = RasterOwnedMap::new();
    assets.insert("asset-1".into(), semio_s_artifact_raster_raster_model::image_asset_child_handle("asset-1", &RasterImageAsset { mime: "image/png".into(), data: b"abc".to_vec() })).expect("bounded fixture operation succeeds");
    let mut params = RasterOwnedMap::new();
    params.insert("brightness".into(), semio_framework_value::DslValue::float(0.06)).expect("bounded fixture operation succeeds");
    params.insert("label".into(), semio_framework_value::DslValue::String("Warm \"Curve\"".to_string())).expect("bounded fixture operation succeeds");
    params.insert("enabled".into(), semio_framework_value::DslValue::Bool(true)).expect("bounded fixture operation succeeds");
    params.insert("fallback".into(), semio_framework_value::DslValue::Null).expect("bounded fixture operation succeeds");
    params
        .insert(
            "curves".into(),
            semio_framework_value::DslValue::Array(vec![
                semio_framework_value::DslValue::Array(vec![semio_framework_value::DslValue::float(0.0), semio_framework_value::DslValue::float(0.0)]),
                semio_framework_value::DslValue::Array(vec![semio_framework_value::DslValue::float(0.25), semio_framework_value::DslValue::float(0.2)]),
                semio_framework_value::DslValue::Array(vec![semio_framework_value::DslValue::float(1.0), semio_framework_value::DslValue::float(1.0)]),
            ]),
        )
        .expect("bounded fixture operation succeeds");
    params.insert("nested".into(), semio_framework_value::DslValue::Object(vec![("inner".to_string(), semio_framework_value::DslValue::float(1.5))])).expect("bounded fixture operation succeeds");
    RasterSnapshot {
        schema: RASTER_DOCUMENT_SCHEMA.into(),
        id: "doc-1".into(),
        title: Some("Representative \"Doc\"".into()),
        canvas: Default::default(),
        guides: Vec::new(),
        assets,
        layers: vec![
            RasterLayerNode::Pixel {
                id: "pixel-1".into(),
                name: "Pixel One".into(),
                visible: true, locked: false, clipping: false, alpha_locked: false,
                opacity: 1.0,
                blend_mode: Default::default(),
                transform: RasterTransform::default(),
                mask: Some(RasterLayerMask { enabled: true, linked: false, invert: true, width: Some(64), height: None, image_key:Some("asset-1".into()), transform:RasterTransform {x:-4.0,y:2.0,..RasterTransform::default()} }),
                width: Some(256),
                height: Some(256),
                image_key: Some("asset-1".into()),
                content: None,
                style: None,
            },
            RasterLayerNode::Group {
                id: "group-1".into(),
                name: "Group / Nested".into(),
                visible: false, locked: false, clipping: false,
                opacity: 0.5,
                blend_mode: "screen".parse().unwrap(),
                transform: RasterTransform {x:1.0,y:-2.0,a:1.5,b:0.25,c:-0.5,d:0.75},
                mask: None,
                children: vec![
                    RasterLayerNode::Pixel {
                        id: "pixel-2".into(),
                        name: "Child Pixel".into(),
                        visible: true, locked: false, clipping: false, alpha_locked: false,
                        opacity: 0.75,
                        blend_mode: "multiply".parse().unwrap(),
                        transform: RasterTransform::default(),
                        mask: None,
                        width: None,
                        height: None,
                        image_key: None,
                        content: None,
                        style: None,
                    },
                    RasterLayerNode::Group { id: "group-2".into(), name: "Nested Group".into(), visible: true, locked: false, clipping: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), mask: None, children: Vec::new(), style: None },
                ],
                style: None,
            },
            RasterLayerNode::Adjustment { id: "adjust-1".into(), name: "Curves & Co".into(), visible: true, locked: false, clipping: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), adjustment_kind: "curves".into(), params },
        ],
    }
}

#[semio_framework_async_macros::async_test]
async fn semio_example_dsl_round_trips() {
    let fixture = semio_s_artifact_raster_raster_io::testing::raster_image_test_snapshot();
    semio_os_store_test_support::assert_dsl_round_trip_cold(&fixture, semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot);
    let printed = print_dsl(&fixture);
    let reparsed = parse_dsl(&printed).expect("parse printed semio fixture");
    assert_eq!(reparsed.id, fixture.id);
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(reparsed);
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(fixture);
}

#[semio_framework_async_macros::async_test]
async fn raster_dsl_round_trips_representative_document() {
    let document = representative_raster_document();
    semio_os_store_test_support::assert_dsl_round_trip_cold(&document, semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot);
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
}
