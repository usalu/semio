use crate::snapshot::*;
use semio_s_artifact_procedural_3d_io_text::snapshot as generation3d_dsl;
use semio_framework_artifact_flow_flow::Widget;
use semio_os_store_test_support as test_support;

#[test]
fn dsl_pack_equivalence_empty_projection() {
    test_support::assert_dsl_pack_equivalence_cold(&Generation3dSnapshot::default(), Generation3dSnapshot::retire_cold);
}

#[test]
fn dsl_pack_equivalence_example_fixture() {
    let projection = semio_s_artifact_procedural_3d_model::snapshot::Generation3dSnapshotRead::new(generation3d_dsl::parse_dsl(generation3d_dsl::GENERATION3D_EXAMPLE_HEX_COLUMN_TEXT).expect("parse 🌀️default.generation3d fixture"));
    test_support::assert_dsl_pack_equivalence_cold(&*projection, Generation3dSnapshot::retire_cold);
}

#[test]
fn dsl_pack_equivalence_with_generation_state() {
    let mut projection = Generation3dSnapshot::default();
    let mut values: semio_framework_artifact_playbook_playbook::PlaybookValues = semio_framework_artifact_playbook_playbook::PlaybookValues::new();
    values.insert("count".into(), semio_framework_value::DslValue::float(3.5));
    projection.generation = semio_framework_artifact_playbook_playbook::GenerationPlayState {
        generations: vec![semio_framework_artifact_playbook_playbook::FormGeneration { id: "generation-1".into(), name: "Generation 1".into(), values }],
        selected_generation_id: Some("generation-1".into()),
        preview_text: Some("42".into()),
    }
    .into();
    let projection = semio_s_artifact_procedural_3d_model::snapshot::Generation3dSnapshotRead::new(projection);
    test_support::assert_dsl_pack_equivalence_cold(&*projection, Generation3dSnapshot::retire_cold);
}

#[test]
fn dsl_pack_equivalence_covers_every_widget_kind() {
    let mut projection = Generation3dSnapshot::default();
    projection.host_snapshot.widgets = vec![
        Widget::InputSlider { id: "slider".into(), label: "Number".into(), value: 2.0, min: 0.0, max: 10.0, step: 0.5 },
        Widget::InputImage { id: "image".into(), src: "data:image/png;base64,abc".into() },
        Widget::Variable { id: "variable".into(), name: "value".into(), schema: "dictionary".into() },
        Widget::OutputAction { id: "action".into(), action: "export".into() },
        Widget::OutputExport { id: "export".into(), format: "gltf".into() },
        Widget::Cluster { id: "cluster".into(), name: "Group".into(), tree: Default::default(), flow: Default::default(), params: semio_framework_artifact_flow_flow::neural::Dictionary::new().insert("mode", semio_framework_artifact_flow_flow::neural::Value::Atom(semio_framework_artifact_flow_flow::neural::Atom::String("repeat".into()))).insert("maximum", semio_framework_artifact_flow_flow::neural::Value::Atom(semio_framework_artifact_flow_flow::neural::Atom::Integer(4))) },
    ];
    projection.host_snapshot.synapses = vec![];
    let projection = semio_s_artifact_procedural_3d_model::snapshot::Generation3dSnapshotRead::new(projection);
    test_support::assert_dsl_pack_equivalence_cold(&*projection, Generation3dSnapshot::retire_cold);
}

#[test]
fn pack_round_trips() {
    let projection = semio_s_artifact_procedural_3d_model::snapshot::Generation3dSnapshotRead::new(generation3d_dsl::parse_dsl(generation3d_dsl::GENERATION3D_EXAMPLE_HEX_COLUMN_TEXT).expect("parse fixture"));
    let bytes = encode(&projection);
    assert!(bytes.starts_with(&semio_os_kernel::os_semio::BINARY_MAGIC), "a whole-document `ArtifactPack` encode carries the semio binary container magic, not the mounted streaming prefix");
    let decoded = semio_s_artifact_procedural_3d_model::snapshot::Generation3dSnapshotRead::new(decode(&bytes).expect("decode"));
    assert_eq!(*decoded, *projection, "pack round trip diverged");
    let mut wrong = bytes;
    wrong[..semio_os_kernel::os_semio::BINARY_MAGIC.len()].copy_from_slice(&[0; semio_os_kernel::os_semio::BINARY_MAGIC.len()]);
    assert!(decode(&wrong).is_err(), "a corrupted container magic must be rejected");
}
