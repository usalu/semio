use crate::snapshot::*;
use semio_os_store_test_support as test_support;
use pack::snapshot::ArtifactDsl;
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshotRead;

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
        Widget::Cluster { id: "cluster".into(), name: "Group".into(), tree: Default::default(), flow: Default::default(), params: Default::default() },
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
