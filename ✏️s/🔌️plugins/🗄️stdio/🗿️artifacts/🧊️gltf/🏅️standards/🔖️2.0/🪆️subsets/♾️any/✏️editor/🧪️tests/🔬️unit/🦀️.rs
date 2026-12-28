use super::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly;

#[test]
fn original_native_receiver_reads_gltf_leaf_records() {
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::{
        GltfAccessor, GltfAnimation, GltfBuffer, GltfBufferView, GltfImage, GltfMaterial,
        GltfSampler, GltfSkin, GltfTexture,
    };

    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️native-wire-records.json")).unwrap();
    check_native_owner::<GltfAccessor>(&fixture["GltfAccessor"]);
    check_native_owner::<GltfAnimation>(&fixture["GltfAnimation"]);
    check_native_owner::<GltfBuffer>(&fixture["GltfBuffer"]);
    check_native_owner::<GltfBufferView>(&fixture["GltfBufferView"]);
    check_native_owner::<GltfImage>(&fixture["GltfImage"]);
    check_native_owner::<GltfMaterial>(&fixture["GltfMaterial"]);
    check_native_owner::<GltfSampler>(&fixture["GltfSampler"]);
    check_native_owner::<GltfSkin>(&fixture["GltfSkin"]);
    check_native_owner::<GltfTexture>(&fixture["GltfTexture"]);
}

#[test]
fn original_native_receiver_reads_tagged_cameras() {
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::{
        GltfCamera, GltfOrthographic, GltfPerspective,
    };

    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../../../🚪️io/🎬️scene-assembly/🧪️tests/🧫️fixtures/camera-package.gltf"
    )).unwrap();
    check_native_owner::<GltfPerspective>(&fixture["cameras"][0]["perspective"]);
    check_native_owner::<GltfOrthographic>(&fixture["cameras"][1]["orthographic"]);
    for camera in fixture["cameras"].as_array().unwrap() {
        check_native_owner::<GltfCamera>(camera);
    }
}

fn check_native_owner<T>(value: &serde_json::Value)
where
    T: semio_framework_value::NativeReceive<semio_framework_value::DslValue>
        + semio_framework_value::FromValue
        + PartialEq
        + std::fmt::Debug,
{
    use semio_framework_pack_json::{JsonMemberPolicy, from_json_str};
    use semio_framework_value::DslValue;
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;

    let source: DslValue = from_json_str(&value.to_string(), JsonMemberPolicy::Reject).unwrap();
    let expected = T::from_value(source.clone()).unwrap();
    let mut caller = OriginalWorkFixture::new();
    let grant = OriginalWorkFixture::stock();
    let received: T = caller.receive_native(source, grant);
    assert_eq!(received, expected);
    caller.retire_owned(received, grant);
}

#[test]
fn original_native_receiver_reads_gltf_wire_scalars() {
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::{
        GltfAccessorType, GltfAlphaMode, GltfAnimationPath, GltfComponentType, GltfInterpolation,
    };

    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️native-wire-scalars.json")).unwrap();
    check_native_scalar::<GltfComponentType>(&fixture["componentCodes"], &fixture["invalidComponentCodes"]);
    check_native_scalar::<GltfAccessorType>(&fixture["accessorKinds"], &fixture["invalidAccessorKinds"]);
    check_native_scalar::<GltfAlphaMode>(&fixture["alphaModes"], &fixture["invalidAlphaModes"]);
    check_native_scalar::<GltfAnimationPath>(&fixture["animationPaths"], &fixture["invalidAnimationPaths"]);
    check_native_scalar::<GltfInterpolation>(&fixture["interpolations"], &fixture["invalidInterpolations"]);
}

fn check_native_scalar<T: semio_framework_value::NativeReceive<semio_framework_value::DslValue> + semio_framework_value::ToValue>(
    valid: &serde_json::Value,
    invalid: &serde_json::Value,
) {
    use semio_framework_pack_json::{JsonMemberPolicy, from_json_str};
    use semio_framework_value::DslValue;
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;

    for (cases, accepted) in [(valid, true), (invalid, false)] {
        for value in cases.as_array().unwrap() {
            let source: DslValue = from_json_str(&value.to_string(), JsonMemberPolicy::Reject).unwrap();
            let expected = source.clone();
            let mut caller = OriginalWorkFixture::new();
            let grant = OriginalWorkFixture::stock();
            match caller.try_receive_native::<_, T>(source, grant) {
                Ok(decoded) => {
                    assert!(accepted);
                    assert_eq!(decoded.to_value(), expected);
                    caller.retire_owned(decoded, grant);
                }
                Err(error) => {
                    assert!(!accepted, "{error:?}");
                    caller.retire_owned(error, grant);
                }
            }
            caller.finish();
        }
    }
}

#[test]
fn original_native_receiver_preserves_gltf_extension_json() {
    use semio_framework_pack_json::{JsonMemberPolicy, from_json_str};
    use semio_framework_value::DslValue;
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfJson;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧬️schema/📸️snapshot/🧵️source-form-and-json/🧪️tests/native-json.json")).unwrap();
    let wire = fixture["wire"].as_str().unwrap();
    let source: DslValue = from_json_str(wire, JsonMemberPolicy::Reject).unwrap();
    let expected: GltfJson = from_json_str(wire, JsonMemberPolicy::Reject).unwrap();
    let mut caller = OriginalWorkFixture::new();
    let grant = OriginalWorkFixture::stock();
    let decoded: GltfJson = caller.receive_native(source, grant);
    assert_eq!(decoded, expected);
    caller.retire_owned(decoded, grant);
    caller.finish();
}

#[semio_framework_async_macros::async_test]
async fn create_editor_builds_a_definition_for_the_editor_role() {
    let def = create_gltf_any_editor();
    assert_eq!(def.role, semio_plugin::AppRole::Editor);
    assert_eq!(def.dialect, GLTF_ANY_DIALECT.into());
}

#[semio_framework_async_macros::async_test]
async fn editor_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<GltfAnyEditor as ArtifactEditor>::DIALECT, GLTF_ANY_DIALECT);
}

#[semio_framework_async_macros::async_test]
async fn editor_and_viewer_share_one_dialect() {
    semio_plugin::artifact_app_laws::assert_editor_and_viewer_share_dialect::<GltfAnyEditor, crate::viewer::gltf::GltfAnyViewer>().await;
}

semio_plugin::history_edit_acceptance_law!("stdio", super::GltfAnyEditor, || semio_plugin::App { definition: super::create_gltf_any_editor(), examples: Vec::new() }, "../../..");

#[test]
fn natural_file_codec_declares_the_exact_kind_extension_and_media_type() {
    let codec = <GltfAnyEditor as ArtifactEditor>::natural_file_codec().expect("natural codec");
    assert_eq!((codec.format_kind, codec.extension, codec.media_type, codec.binary), ("s.stdio.gltf@2.0", ".gltf", "model/gltf+json", false));
}

#[test]
fn natural_gltf_opens_json_and_glb_agrees_with_an_independent_container_header_check_and_keeps_edits() {
    let source = include_bytes!("../🧫️fixtures/📂️natural/sample.gltf");
    let snapshot = <GltfAnyEditor as ArtifactEditor>::decode_natural_file(source).expect("gltf opens");
    assert_eq!(snapshot.document.nodes[0].translation, Some([1.0, 2.0, 3.0]));
    let event = editing::SnapshotEditEvent::SetValue { path: editing::TRANSFORM_PATH.into(), value: semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(r#"{"translate":[0,10,0]}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()) };
    let rows = <GltfAnyEditor as editing::SnapshotEditingEditor>::snapshot_edit_emit(&event, &snapshot).expect("transform resolves");
    assert_eq!(rows.artifact_mutations.len(), 1);
    let mut moved = snapshot.clone();
    rows.artifact_mutations.iter().for_each(|mutation| assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut moved, mutation).messages().is_empty()));
    assert_eq!(moved.document.nodes[0].translation, Some([1.0, 12.0, 3.0]));
    assert_eq!(moved.document.nodes[0].name, snapshot.document.nodes[0].name);
    let moved_saved = <GltfAnyEditor as ArtifactEditor>::encode_natural_file(&moved).expect("moved gltf saves");
    assert_eq!(<GltfAnyEditor as ArtifactEditor>::decode_natural_file(&moved_saved).expect("moved gltf reopens").document.nodes[0].translation, Some([1.0, 12.0, 3.0]));
    let model = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::export::encode_glb;
    let glb = model(&snapshot).expect("glb encodes");
    assert_eq!((&glb[0..4], u32::from_le_bytes(glb[4..8].try_into().unwrap()), u32::from_le_bytes(glb[8..12].try_into().unwrap()) as usize), (&b"glTF"[..], 2, glb.len()));
    assert_eq!(&glb[16..20], b"JSON");
    let from_glb = <GltfAnyEditor as ArtifactEditor>::decode_natural_file(&glb).expect("glb opens");
    assert_eq!(from_glb.document.nodes, snapshot.document.nodes);
    let saved = <GltfAnyEditor as ArtifactEditor>::encode_natural_file(&from_glb).expect("gltf saves");
    assert_eq!(<GltfAnyEditor as ArtifactEditor>::decode_natural_file(&saved).expect("gltf reopens").document.nodes, snapshot.document.nodes);
    let parsed = semio_framework_pack_json::parse(std::str::from_utf8(&moved_saved).expect("gltf is text"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the saved gltf is valid JSON");
    assert_eq!(semio_framework_pack_json::to_dsl_value(&parsed).get("nodes").and_then(|nodes| nodes.as_array()).map(|nodes| nodes.len()), Some(1));
    assert!(<GltfAnyEditor as ArtifactEditor>::decode_natural_file(include_bytes!("../🧫️fixtures/📂️natural/invalid.gltf")).is_err());
    assert!(<GltfAnyEditor as ArtifactEditor>::decode_natural_file(b"glTF\x02\0\0\0").is_err());
}

fn reference() -> semio_framework_value::DslValue {
    semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(include_str!("../🧫️fixtures/📂️natural/expected.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the reference fixture parses"))
}

fn numbers(value: &semio_framework_value::DslValue) -> Vec<f64> {
    value.as_array().expect("an array").iter().map(|item| item.as_f64().expect("a number")).collect()
}

fn rows(value: &semio_framework_value::DslValue) -> Vec<Vec<f64>> {
    value.as_array().expect("an array").iter().map(numbers).collect()
}

#[test]
fn natural_gltf_and_glb_decode_to_what_the_independent_reference_writer_produced() {
    let expected = reference();
    let reference_nodes = expected.get("nodes").unwrap().as_array().unwrap();
    for source in [&include_bytes!("../🧫️fixtures/📂️natural/sample.gltf")[..], &include_bytes!("../🧫️fixtures/📂️natural/sample.glb")[..]] {
        let snapshot = <GltfAnyEditor as ArtifactEditor>::decode_natural_file(source).expect("the file opens");
        assert_eq!(snapshot.document.nodes.len(), reference_nodes.len());
        snapshot.document.nodes.iter().zip(reference_nodes).for_each(|(node, reference)| {
            assert_eq!(node.name.as_deref(), reference.get("name").and_then(|name| name.as_str()));
            assert_eq!(node.translation.map(|translation| translation.to_vec()), Some(numbers(reference.get("translation").unwrap())));
        });
    }
}

#[test]
fn the_scene_places_accessor_triangles_by_the_node_transform() {
    let snapshot = <GltfAnyEditor as ArtifactEditor>::decode_natural_file(include_bytes!("../🧫️fixtures/📂️natural/triangle.gltf")).expect("the triangle opens");
    let assembly = scene_assembly::assemble(&snapshot, None);
    assert_eq!((assembly.instances.len(), assembly.meshes[0].vertex_count, assembly.statistics.triangles), (1, 3, 1));
    let position = snapshot.document.meshes[0].primitives[0].attributes.iter().find(|(name, _)| name.as_str() == "POSITION").map(|(_, accessor)| *accessor).expect("positions");
    let local = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::decode_accessor(&snapshot.document, &snapshot.buffers, position).expect("positions decode");
    let scene = assembly.instances[0].matrix;
    let expected = rows(reference().get("triangleWorld").unwrap());
    assert_eq!(local.components.len(), 3 * expected.len());
    local.components.chunks_exact(3).zip(&expected).for_each(|(point, world)| {
        let drawn: [f64; 3] = std::array::from_fn(|axis| scene[axis] * point[0] + scene[4 + axis] * point[1] + scene[8 + axis] * point[2] + scene[12 + axis]);
        [world[0], -world[2], world[1]].iter().zip(drawn).for_each(|(want, got)| assert!((want - got).abs() < 1e-9, "{drawn:?} is not {world:?} turned to Z-up"));
    });
}

#[test]
fn the_glb_encode_path_round_trips_through_the_natural_decoder() {
    let snapshot = <GltfAnyEditor as ArtifactEditor>::decode_natural_file(include_bytes!("../🧫️fixtures/📂️natural/triangle.gltf")).expect("the triangle opens");
    let glb = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::export::encode_glb(&snapshot).expect("glb encodes");
    assert_eq!(&glb[0..4], b"glTF");
    let reopened = <GltfAnyEditor as ArtifactEditor>::decode_natural_file(&glb).expect("glb reopens");
    assert_eq!(reopened.document.nodes, snapshot.document.nodes);
    assert_eq!(reopened.document.meshes, snapshot.document.meshes);
    assert_eq!(reopened.buffers[0], snapshot.buffers[0]);
}

#[test]
fn the_independent_container_reader_accepts_the_edited_glb_and_returns_the_edited_nodes() {
    let snapshot = <GltfAnyEditor as ArtifactEditor>::decode_natural_file(include_bytes!("../🧫️fixtures/📂️natural/triangle.gltf")).expect("the triangle opens");
    let event = editing::SnapshotEditEvent::SetValue { path: editing::TRANSFORM_PATH.into(), value: semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(r#"{"translate":[0,10,0]}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()) };
    let rows = <GltfAnyEditor as editing::SnapshotEditingEditor>::snapshot_edit_emit(&event, &snapshot).expect("transform resolves");
    let mut edited = snapshot.clone();
    rows.artifact_mutations.iter().for_each(|mutation| assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut edited, mutation).messages().is_empty()));
    let glb = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::export::encode_glb(&edited).expect("glb encodes");
    let by_oracle = semio_s_artifact_stdio_gltf_test_oracle::standards::v2_0::subsets::any::round_trip(&glb).expect("the independent reader accepts the edited container");
    let reopened = <GltfAnyEditor as ArtifactEditor>::decode_natural_file(&by_oracle).expect("the independent output reopens");
    assert_eq!(reopened.document.nodes, edited.document.nodes);
    assert_eq!(reopened.document.nodes[0].translation, Some([1.0, 12.0, 3.0]));
    assert_eq!(reopened.buffers[0], edited.buffers[0]);
    let saved = <GltfAnyEditor as ArtifactEditor>::encode_natural_file(&edited).expect("gltf saves");
    let projected = semio_s_artifact_stdio_gltf_test_oracle::standards::v2_0::subsets::any::project_gltf(&glb);
    assert!(projected.is_ok() && !saved.is_empty());
}

/// 🚧️ No declared action of this editor leads nowhere.
#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::EditorApp<GltfAnyEditor>>(create_gltf_any_editor).await;
}

#[test]
fn raw_node_edits_reset_only_the_affected_document_view() {
    use crate::viewer::gltf::surface::view::{remember, hidden_of, folded_of};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️snapshot-view.json")).expect("fixture");
    let first = fixture["document"].as_str().expect("document");
    let other = fixture["other"].as_str().expect("other");
    let count = fixture["count"].as_u64().expect("count") as usize;
    let hidden: Vec<u32> = serde_json::from_value(fixture["hidden"].clone()).expect("hidden");
    let folded: Vec<u32> = serde_json::from_value(fixture["folded"].clone()).expect("folded");
    let mut config = GltfViewConfig::default();
    config.hidden = remember(&remember(&[], first, count, &hidden), other, count, &hidden);
    config.collapsed = remember(&remember(&[], first, count, &folded), other, count, &folded);
    let event = editing::SnapshotEditEvent::MoveValue { from: fixture["moveFrom"].as_str().unwrap().into(), path: fixture["moveTo"].as_str().unwrap().into() };
    for change in snapshot_view_changes(&event, &config, first) {
        match change { GltfViewConfigMutation::Hidden(value) => config.hidden = value, GltfViewConfigMutation::Collapsed(value) => config.collapsed = value, _ => panic!("unexpected change") }
    }
    assert!(hidden_of(&config, first, count).is_empty());
    assert!(folded_of(&config, first, count).is_empty());
    assert_eq!(hidden_of(&config, other, count), hidden);
    assert_eq!(folded_of(&config, other, count), folded);
    let property = editing::SnapshotEditEvent::SetValue { path: fixture["property"].as_str().unwrap().into(), value: semio_framework_value::DslValue::Null };
    assert!(snapshot_view_changes(&property, &config, first).is_empty());
    let replace = editing::SnapshotEditEvent::ReplaceSource { source: String::new() };
    assert!(snapshot_view_changes(&replace, &config, first).contains(&GltfViewConfigMutation::FrameEpoch(1.0)));
}
