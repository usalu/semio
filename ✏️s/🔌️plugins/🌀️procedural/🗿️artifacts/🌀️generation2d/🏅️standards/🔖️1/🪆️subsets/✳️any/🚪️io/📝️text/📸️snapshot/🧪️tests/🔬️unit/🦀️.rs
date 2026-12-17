use crate::snapshot::*;
use semio_os_store_test_support as test_support;
use pack::snapshot::ArtifactDsl;
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshotRead;

#[test]
fn preview_text_keeps_authored_baseline_family_and_affine() {
    let fixture = semio_framework_pack_json::parse(include_str!("../../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🧪️tests/🧫️fixtures/text-preview.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for row in fixture.get("cases").unwrap().as_array().unwrap() {
        let layer = preview_text_layer(row).unwrap();
        assert_eq!(layer.get("x").and_then(|v| v.as_f64()), row.get("x").and_then(|v| v.as_f64()));
        assert_eq!(layer.get("y").unwrap().as_f64().unwrap() + row.get("size").unwrap().as_f64().unwrap(), row.get("y").unwrap().as_f64().unwrap());
        let text = layer.get("text").unwrap();
        assert_eq!(text.get("content"), row.get("content"));
        assert_eq!(text.get("fontFamily"), row.get("family"));
        assert_eq!(text.get("size").and_then(|v| v.as_f64()), row.get("size").and_then(|v| v.as_f64()));
    }
    let unknown = semio_framework_pack_json::parse(r#"{"x":0,"y":0,"size":12,"content":"x","family":"Unknown"}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let missing = semio_framework_pack_json::parse(r#"{"x":0,"y":0,"size":12,"content":"x"}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert!(preview_text_layer(&unknown).is_none());
    assert!(preview_text_layer(&missing).is_none());
}

#[test]
fn preview_text_handle_preserves_kernel_content_and_transform() {
    use semio_os_flow::{DrawingFontFamily, DrawingKernel};
    let handle = semio_os_flow::with_drawing_kernel(|kernel| {
        let text = kernel.text(12.0, 24.0, "Maß & <قطعة> 𐐷", 16.0, DrawingFontFamily::KellySlab).unwrap();
        Ok(kernel.translate(&text, 5.0, 6.0).unwrap())
    }).unwrap();
    let layers = scene_layers_from_drawing_handle(handle.as_str(), "text");
    assert_eq!(layers.len(), 1);
    assert_eq!(layers[0].get("x").and_then(|v| v.as_f64()), Some(12.0));
    assert_eq!(layers[0].get("y").and_then(|v| v.as_f64()), Some(8.0));
    assert_eq!(layers[0].get("text").and_then(|v| v.get("content")).and_then(|v| v.as_str()), Some("Maß & <قطعة> 𐐷"));
    assert_eq!(layers[0].get("text").and_then(|v| v.get("fontFamily")).and_then(|v| v.as_str()), Some("Kelly Slab"));
    let matrix = layers[0].get("transform").and_then(|v| v.as_array()).unwrap();
    assert_eq!(matrix.iter().map(|v| v.as_f64().unwrap()).collect::<Vec<_>>(), vec![1.0, 0.0, 0.0, 1.0, 5.0, 6.0]);
    semio_os_flow::dispose_drawing(handle.as_str());
}

#[test]
fn received_text_layer_keeps_original_unicode_affine_and_style() {
    use semio_framework_value::DslValue;
    let vector = |values: &[f64]| DslValue::Array(values.iter().copied().map(DslValue::float).collect());
    let stroke = DslValue::object([
        ("cap".into(), DslValue::String("butt".into())),
        ("join".into(), DslValue::String("miter".into())),
        ("color".into(), vector(&[0.0, 0.5, 1.0, 1.0])),
        ("width".into(), DslValue::float(1.25)),
    ]);
    let body = DslValue::object([
        ("content".into(), DslValue::String("Grüße 東京 🐈\nA&B".into())),
        ("family".into(), DslValue::String("Noto Emoji".into())),
        ("fill".into(), vector(&[0.5, 0.0, 0.25, 1.0])),
        ("opacity".into(), DslValue::float(0.75)),
        ("size".into(), DslValue::float(14.0)),
        ("stroke".into(), stroke),
        ("transform".into(), vector(&[1.0, -0.5, 2.0, 1.5, 7.0, -9.0])),
        ("x".into(), DslValue::float(10.0)),
        ("y".into(), DslValue::float(20.0)),
    ]);
    let handle = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let evaluation = format!(r#"{{"visible":{{"out":{{"$schema":"draw.drawing","handle":"{handle}","kind":"text","projection":"unsupported"}}}}}}"#);
    let absent = evaluated_drawing_layers_with_text("{}", "preview", |_| Some(&body));
    assert!(absent.is_empty(), "a reply cannot introduce a drawing absent from the evaluation");
    let mut lookups = 0;
    let layers = evaluated_drawing_layers_with_text(&evaluation, "preview", |candidate| {
        lookups += 1;
        (candidate == handle).then_some(&body)
    });
    assert_eq!(lookups, 1);
    let [layer] = layers.as_slice() else { panic!("expected exactly one accepted drawing") };
    let field = |key| layer.get(key).unwrap();
    assert_eq!(field("id").as_str().unwrap(), format!("preview-{handle}-0"));
    assert_eq!(field("y").as_f64(), Some(6.0));
    assert_eq!(field("opacity").as_f64(), Some(0.75));
    assert_eq!(field("text").get("content").and_then(|v| v.as_str()), Some("Grüße 東京 🐈\nA&B"));
    assert_eq!(field("text").get("fontFamily").and_then(|v| v.as_str()), Some("Noto Emoji"));
    assert_eq!(field("transform").as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect::<Vec<_>>(), [1.0, -0.5, 2.0, 1.5, 7.0, -9.0]);
    assert_eq!(field("stroke").get("width").and_then(|v| v.as_f64()), Some(1.25));
    assert_eq!(field("fill").get("color").unwrap().as_array().unwrap()[2].as_f64(), Some(0.25));
}

#[test]
fn default_snapshot_parses_the_bundled_example() {
    let snapshot = Generation2dSnapshotRead::new(default_snapshot());
    assert!(!snapshot.host_snapshot.widgets.is_empty());
}

//#region 🔖️DslTests
#[test]
fn dsl_round_trip_empty_projection() {
    test_support::assert_dsl_round_trip_cold(&Generation2dSnapshot::default(), Generation2dSnapshot::retire_cold);
    test_support::assert_dsl_pack_equivalence_cold(&Generation2dSnapshot::default(), Generation2dSnapshot::retire_cold);
}

#[test]
fn dsl_round_trip_example_fixture() {
    let projection = semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshotRead::new(Generation2dSnapshot::parse_dsl(GENERATION2D_EXAMPLE_TEXT).expect("parse 🌀️default.generation2d fixture"));
    test_support::assert_dsl_round_trip_cold(&*projection, Generation2dSnapshot::retire_cold);
    test_support::assert_dsl_pack_equivalence_cold(&*projection, Generation2dSnapshot::retire_cold);
}

#[test]
fn dsl_round_trip_with_generation_state() {
    let mut projection = Generation2dSnapshot::default();
    let mut values = semio_framework_artifact_playbook_playbook::PlaybookValues::new();
    values.insert("count".into(), semio_framework_value::DslValue::float(3.5));
    projection.generation.cold_builder_mut().expect("unique cold generation owner").generations.push(FormGeneration { id: "generation-1".into(), name: "Generation 1".into(), values });
    projection.generation.cold_builder_mut().expect("unique cold generation owner").selected_generation_id = Some("generation-1".into());
    projection.generation.cold_builder_mut().expect("unique cold generation owner").preview_text = Some("42".into());
    let projection = semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshotRead::new(projection);
    test_support::assert_dsl_round_trip_cold(&*projection, Generation2dSnapshot::retire_cold);
    test_support::assert_dsl_pack_equivalence_cold(&*projection, Generation2dSnapshot::retire_cold);
}

#[test]
fn dsl_round_trip_covers_every_widget_kind() {
    let mut projection = Generation2dSnapshot::default();
    projection.host_snapshot.widgets = vec![
        Widget::InputSlider { id: "slider".into(), label: "Number".into(), value: 2.0, min: 0.0, max: 10.0, step: 0.5 },
        Widget::InputImage { id: "image".into(), src: "data:image/png;base64,abc".into() },
        Widget::Variable { id: "variable".into(), name: "value".into(), schema: "dictionary".into() },
        Widget::OutputAction { id: "action".into(), action: "export".into() },
        Widget::OutputExport { id: "export".into(), format: "svg".into() },
        Widget::Cluster { id: "cluster".into(), name: "Group".into(), tree: Default::default(), flow: Default::default() },
    ];
    projection.host_snapshot.synapses = vec![];
    let projection = semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshotRead::new(projection);
    test_support::assert_dsl_round_trip_cold(&*projection, Generation2dSnapshot::retire_cold);
    test_support::assert_dsl_pack_equivalence_cold(&*projection, Generation2dSnapshot::retire_cold);
}
//#endregion 🔖️DslTests

//#region 🔖️CommandEnvelopeTests
/// 🎫️ CW7 command-envelope law: proves `Generation2dMutation`'s `Edit` round-trips through
/// `protocol::MutationEnvelope`s beside this file's existing dsl/pack round-trip laws.
///
/// The replaced id is READ OUT of the very document the store is opened on — `replace-widget` is
/// fail-closed on an unknown id (`mutation.target-missing`), and the 2d default document is
/// `semio_framework_artifact_flow_flow::FlowHostSnapshot::default()`'s three-widget starter graph, which
/// carries no `note-*` widget at all.
#[semio_framework_async_macros::async_test]
async fn command_envelope_round_trip_holds_for_an_applied_operation() {
    use semio_s_artifact_procedural_2d_mutations::Generation2dMutation;
    use protocol::{ArtifactId, Edit, SchemaId};
    use store::os_store::store_schema::ArtifactCommand;

    let document = semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshotRead::new(Generation2dSnapshot::default());
    let replaced_id = semio_s_artifact_procedural_2d_model::widget_id(document.host_snapshot.widgets.last().expect("the 2d default document is a non-empty starter graph")).to_string();
    let mut store = semio_s_artifact_procedural_2d_testkit::store_fixture::document_store(Generation2dSnapshot::default()).await;
    store.dispatch(ArtifactCommand::Apply { mutations: vec![semio_s_artifact_procedural_2d_mut_widgets::replace_widget(Widget::InputNote { id: replaced_id, text: String::new() })], transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("apply");
    let edit: &Edit<Generation2dMutation> = store.envelope().vcs.edits.last().expect("dispatch must have recorded an edit");
    test_support::assert_command_envelope_round_trip::<Generation2dSnapshot, Generation2dMutation>(edit, &ArtifactId(store.envelope().id.clone()), &SchemaId(store.envelope().schema.clone())).await;
    semio_s_artifact_procedural_2d_testkit::store_fixture::close(store);
}
/// 🎚️ Committing the Demo slider preserves inhabited operator dictionaries and records the new width.
#[semio_framework_async_macros::async_test]
async fn committed_demo_width_retires_displaced_projection() {
    use store::os_store::store_schema::ArtifactCommand;
    let mut store = semio_s_artifact_procedural_2d_testkit::store_fixture::document_store(default_snapshot()).await;
    let width = |snapshot: &Generation2dSnapshot| snapshot.host_snapshot.widgets.iter().find_map(|widget| match widget {
        Widget::InputSlider { id, value, .. } if id == "slider" => Some(*value),
        _ => None,
    });
    assert_eq!(width(store.snapshot_ref()), Some(30.0));
    let mut identity = semio_plugin::artifact_app_laws::fixture_identity();
    store.dispatch(ArtifactCommand::Apply { mutations: vec![semio_s_artifact_procedural_2d_mut_widgets::change_slider_value("slider", 31.0)], transaction: None }, &mut identity).await.expect("commit Demo width");
    assert_eq!(width(store.snapshot_ref()), Some(31.0));
    store.dispatch(ArtifactCommand::Undo, &mut identity).await.expect("undo Demo width");
    assert_eq!(width(store.snapshot_ref()), Some(30.0));
    store.dispatch(ArtifactCommand::Redo, &mut identity).await.expect("redo Demo width");
    assert_eq!(width(store.snapshot_ref()), Some(31.0));
    semio_s_artifact_procedural_2d_testkit::store_fixture::close(store);
}

//#endregion 🔖️CommandEnvelopeTests

//#region 🔖️DslErrorTests
#[test]
fn dsl_parse_rejects_malformed_text() {
    let error = Generation2dSnapshot::parse_dsl("schema=\"flow.host_snapshot").unwrap_err();
    assert!(error.message.contains("unterminated string literal"), "unexpected error: {}", error.message);
}

#[test]
fn dsl_parse_rejects_missing_required_field() {
    let text = "camera { x=0 y=0 zoom=1 }\nwidgets { }\nsynapses= [ ]\nlayout= { }\ngenerations= [ ]\n";
    let error = Generation2dSnapshot::parse_dsl(text).unwrap_err();
    assert_eq!(error.kind, semio_framework_value::ValueRefusalKind::InvalidValue);
    assert_eq!(error.message, "missing required field 'schema'");
}

#[test]
fn dsl_parse_rejects_missing_camera_block() {
    let error = Generation2dSnapshot::parse_dsl("schema=\"flow.host_snapshot\"\n").unwrap_err();
    assert_eq!(error.kind, semio_framework_value::ValueRefusalKind::InvalidValue);
    assert_eq!(error.message, "missing required field 'camera'");
}

#[test]
fn dsl_parse_rejects_unquoted_value_for_string_field() {
    let text = "schema=123\ncamera { x=0 y=0 zoom=1 }\nwidgets { }\nsynapses= [ ]\nlayout= { }\ngenerations= [ ]\n";
    let error = Generation2dSnapshot::parse_dsl(text).unwrap_err();
    assert!(error.message.contains("expected Text"), "unexpected error: {}", error.message);
}

#[test]
fn dsl_parse_rejects_non_numeric_value_for_number_field() {
    let text = "schema=\"flow.host_snapshot\"\ncamera { x=0 y=0 zoom=1 }\nwidgets { input-slider id=\"s\" value=abc min=0 max=1 step=1 }\nsynapses= [ ]\nlayout= { }\ngenerations= [ ]\n";
    let error = Generation2dSnapshot::parse_dsl(text).unwrap_err();
    assert!(error.message.contains("expected a float"), "unexpected error: {}", error.message);
}

#[test]
fn dsl_parse_rejects_invalid_bool_value() {
    let text = "schema=\"flow.host_snapshot\"\ncamera { x=0 y=0 zoom=1 }\nwidgets { neuron id=\"n\" neuron-kind=math.add preview=maybe input-ports= [ ] output-ports= [ ] params= [ ] }\nsynapses= [ ]\nlayout= { }\ngenerations= [ ]\n";
    let error = Generation2dSnapshot::parse_dsl(text).unwrap_err();
    assert!(error.message.contains("expected 'true' or 'false'"), "unexpected error: {}", error.message);
}

#[test]
fn dsl_parse_rejects_malformed_value_literal() {
    let text = "schema=\"flow.host_snapshot\"\ncamera { x=0 y=0 zoom=1 }\nwidgets { cluster id=\"n\" name=\"n\" tree=bogusvalue flow= [ ] }\nsynapses= [ ]\nlayout= { }\ngenerations= [ ]\n";
    let error = Generation2dSnapshot::parse_dsl(text).unwrap_err();
    assert!(error.message.contains("expected a value literal"), "unexpected error: {}", error.message);
}

#[test]
fn dsl_parse_rejects_unknown_widget_kind() {
    let text = "schema=\"flow.host_snapshot\"\ncamera { x=0 y=0 zoom=1 }\nwidgets { bogus id=\"n\" }\nsynapses= [ ]\nlayout= { }\ngenerations= [ ]\n";
    let error = Generation2dSnapshot::parse_dsl(text).unwrap_err();
    assert!(error.message.contains("expected RBrace"), "unexpected error: {}", error.message);
}
//#endregion 🔖️DslErrorTests

/// 🖍️ The preview lowers authored drawing primitives to the shared canvas path vocabulary.
#[test]
fn preview_primitives_use_drawing_kernel_paths() {
    let fixture = semio_framework_pack_json::parse(include_str!("../🧫️fixtures/🖍️preview-primitives.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("preview primitive fixture");
    for row in fixture.get("rows").and_then(|rows| rows.as_array()).expect("primitive rows") {
        let actual = path_segments_from_node(row.get("node").expect("drawing node"));
        let expected = row.get("segments").and_then(|segments| segments.as_array()).expect("expected segments");
        assert_eq!(&actual, expected, "{}", row.get("id").and_then(|id| id.as_str()).unwrap_or("primitive"));
    }
}

/// 🪟️ A real kernel rectangle reaches the preview as a path instead of an empty layer.
#[test]
fn preview_rect_handle_publishes_its_geometry() {
    use semio_os_flow::DrawingKernel;
    let handle = semio_os_flow::with_drawing_kernel(|kernel| Ok(kernel.rect(0.0, 0.0, 31.0, 10.0).expect("rectangle"))).expect("drawing kernel");
    let layers = scene_layers_from_drawing_handle(handle.as_str(), "preview");
    let fixture = semio_framework_pack_json::parse(include_str!("../🧫️fixtures/🖍️preview-primitives.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture");
    let row = fixture.get("rows").and_then(|rows| rows.as_array()).expect("rows").iter().find(|row| row.get("id").and_then(|id| id.as_str()) == Some("edited-31")).expect("edited width");
    assert_eq!(layers.len(), 1);
    assert_eq!(layers[0].get("segments"), row.get("segments"));
    semio_os_flow::dispose_drawing(handle.as_str());

    use semio_framework_pack_json::{Object, Value};
    use semio_os_flow::{encode_rectangle_projection, LineCap, LineJoin, RectangleStroke, RectangleView};
    let missing_handle = "f".repeat(64);
    assert!(scene_layers_from_drawing_handle(&missing_handle, "preview").is_empty());
    let projection = encode_rectangle_projection(Some(RectangleView {
        x: 0.0, y: 0.0,
        width: row.get("bounds").unwrap().as_array().unwrap()[2].as_f64().unwrap(),
        height: row.get("bounds").unwrap().as_array().unwrap()[3].as_f64().unwrap(),
        transform: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], opacity: 1.0,
        stroke: Some(RectangleStroke { color: [0.0, 0.0, 0.0, 1.0], width: 1.0, cap: LineCap::Butt, join: LineJoin::Miter }),
    }));
    let evaluation: Object = [
        ("$schema".into(), Value::from("draw.drawing")),
        ("handle".into(), Value::from(missing_handle)),
        ("projection".into(), Value::from(projection)),
    ].into_iter().collect();
    let portable = evaluated_drawing_layers(&semio_framework_pack_json::to_string(&Value::Object(evaluation)), "preview");
    assert_eq!(portable.len(), 1);
    assert_eq!(portable[0].get("segments"), row.get("segments"));
    assert_eq!(portable[0].get("stroke").and_then(|stroke| stroke.get("width")).and_then(Value::as_f64), Some(1.0));
}
