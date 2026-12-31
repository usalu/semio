use super::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly;

#[path = "🎚️live-edits/🦀️.rs"]
mod live_edits;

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
    caller.finish();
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
fn every_example_ships_all_it_references_and_saves() {
    for example in <GltfAnyEditor as ArtifactEditor>::examples() {
        let snapshot = gltf_any_editor_example_snapshot(example.id());
        let external = |uri: &Option<String>| uri.as_deref().is_some_and(|uri| !uri.starts_with("data:"));
        assert!(!snapshot.document.meshes.is_empty(), "{} shows nothing", example.id());
        assert!(!snapshot.document.images.iter().any(|image| external(&image.uri)), "{} references an image it does not ship", example.id());
        let saved = <GltfAnyEditor as ArtifactEditor>::encode_natural_file(&snapshot).expect("the example saves");
        <GltfAnyEditor as ArtifactEditor>::decode_natural_file(&saved).expect("the saved example opens");
    }
}

#[test]
fn source_changes_edit_a_document_far_larger_than_one_command() {
    let snapshot = crate::examples::material_balls::decoded_snapshot();
    let source = editing::snapshot_edit_source(&snapshot);
    assert!(source.len() > semio_plugin::RUNTIME_COMMAND_WIRE_MAXIMUM);
    let name = "\"ball-Metal\"";
    let offset = source[..source.find(name).expect("the node name")].chars().count() + 1;
    let changes = format!("[{{\"offset\":{offset},\"delete\":4,\"insert\":\"orb\"}}]");
    let args = semio_framework_value::DslValue::object([("splices".to_string(), semio_framework_value::DslValue::String(changes))]);
    let edited = spliced_source_snapshot(&args, &snapshot).expect("the change applies");
    assert!(edited.document.nodes.iter().any(|node| node.name.as_deref() == Some("orb-Metal")));
    assert_eq!(edited.buffers, snapshot.buffers);
    assert!(spliced_source_snapshot(&semio_framework_value::DslValue::Null, &snapshot).is_err());
}

#[test]
fn natural_file_codec_declares_the_exact_kind_extension_and_media_type() {
    let codec = <GltfAnyEditor as ArtifactEditor>::natural_file_codec().expect("natural codec");
    assert_eq!((codec.format_kind, codec.extension, codec.media_type, codec.binary), ("s.stdio.gltf@2.0", ".glb", "model/gltf-binary", true));
}

#[test]
fn natural_gltf_opens_json_and_glb_agrees_with_an_independent_container_header_check_and_keeps_edits() {
    let source = include_bytes!("../🧫️fixtures/📂️natural/sample.gltf");
    let snapshot = <GltfAnyEditor as ArtifactEditor>::decode_natural_file(source).expect("gltf opens");
    assert_eq!(snapshot.document.nodes[0].translation, Some([1.0, 2.0, 3.0]));
    let event = editing::SnapshotEditEvent::SetValue { path: "/document/nodes/0/translation".into(), value: semio_framework_value::ToValue::to_value(&vec![1.0_f64, 12.0, 3.0]) };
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
    assert_eq!(&moved_saved[0..4], b"glTF");
    let length = u32::from_le_bytes(moved_saved[12..16].try_into().unwrap()) as usize;
    let parsed = semio_framework_pack_json::parse(std::str::from_utf8(&moved_saved[20..20 + length]).expect("the document chunk is text"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the saved glb holds valid JSON");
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
    let event = editing::SnapshotEditEvent::SetValue { path: "/document/nodes/0/translation".into(), value: semio_framework_value::ToValue::to_value(&vec![1.0_f64, 12.0, 3.0]) };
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
fn a_rewritten_source_resets_only_the_view_of_its_document() {
    use crate::viewer::gltf::surface::view::{folded_of, hidden_of};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️snapshot-view.json")).expect("fixture");
    let first = fixture["document"].as_str().expect("document");
    let other = fixture["other"].as_str().expect("other");
    let count = fixture["count"].as_u64().expect("count") as usize;
    let hidden: Vec<u32> = serde_json::from_value(fixture["hidden"].clone()).expect("hidden");
    let folded: Vec<u32> = serde_json::from_value(fixture["folded"].clone()).expect("folded");
    let mut config = GltfViewConfig::default();
    for document in [first, other] {
        config.hidden = lineage::Lineage::of(&config, document, count).marked(&config, &config.hidden, document, &hidden);
        config.collapsed = lineage::Lineage::of(&config, document, count).marked(&config, &config.collapsed, document, &folded);
    }
    let kept = [
        editing::SnapshotEditEvent::MoveValue { from: fixture["moveFrom"].as_str().unwrap().into(), path: fixture["moveTo"].as_str().unwrap().into() },
        editing::SnapshotEditEvent::SetValue { path: fixture["property"].as_str().unwrap().into(), value: semio_framework_value::DslValue::Null },
    ];
    assert!(kept.iter().all(|event| snapshot_view_changes(event, &config, first).is_empty()));
    let changes = snapshot_view_changes(&editing::SnapshotEditEvent::ReplaceSource { source: String::new() }, &config, first);
    assert!(changes.contains(&GltfViewConfigMutation::FrameEpoch(1.0)));
    for change in changes {
        match change {
            GltfViewConfigMutation::Hidden(value) => config.hidden = value,
            GltfViewConfigMutation::Collapsed(value) => config.collapsed = value,
            _ => {}
        }
    }
    assert!(hidden_of(&config, first, count).is_empty() && folded_of(&config, first, count).is_empty());
    assert_eq!((hidden_of(&config, other, count), folded_of(&config, other, count)), (hidden, folded));
}

/// 🕹️ Dispatches `action` through the endpoint its declaration names: a glTF command by its address, else a window action.
async fn dispatch(app: &mut semio_plugin::VcsArtifactApp<semio_plugin::EditorApp<GltfAnyEditor>>, action: &str, args: Option<semio_framework_value::DslValue>, meta: &semio_plugin::ActionMeta, cx: &mut semio_plugin::StepContext<'_>) -> Result<semio_framework::kernel::InvocationResult, semio_framework_job::OriginalTurnFailure> {
    use semio_plugin::PluginApp;
    let close = semio_s_artifact_stdio_contract::testing::mounted_policy().close;
    if gltf_any_editor_rows().any(|row| row.id == action) {
        let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: String::new(), app_id: app.app_id().await.to_string() }, command_id: action.to_string() };
        semio_plugin::with_authoring_identity!(|identity| semio_plugin::artifact_app_laws::dispatch_fixture_command(app, &address, args, None, meta, &mut identity, cx, close).await)
    } else {
        semio_plugin::with_authoring_identity!(|identity| semio_plugin::artifact_app_laws::dispatch_fixture_action(app, action, args, meta, &mut identity, cx, close).await)
    }
}

/// 🙈️ Through the real app: what a view hides or isolates stays on the same nodes through every structural edit of the
/// shared fixture and through its undo and redo. Select All reaches exactly the shown nodes.
#[semio_framework_async_macros::async_test]
async fn hidden_and_isolated_nodes_stay_the_same_through_structural_edits() {
    use semio_framework_value::{DslValue, ToValue};
    use semio_plugin::PluginApp;
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️view-follow.json")).expect("fixture");
    let start = <GltfAnyEditor as ArtifactEditor>::decode_natural_file(fixture["document"].to_string().as_bytes()).expect("the document opens");
    let text = |value: &str| DslValue::String(value.into());
    for scenario in fixture["scenarios"].as_array().expect("scenarios") {
        let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
        let mut app = semio_plugin::with_authoring_identity!(|identity| semio_plugin::artifact_app_laws::new_registered_app::<semio_plugin::EditorApp<GltfAnyEditor>, _>(async { semio_plugin::App { definition: create_gltf_any_editor(), examples: Vec::new() } }, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity).await);
        let meta = semio_plugin::artifact_app_laws::meta("local");
        let effects = vec![semio_s_artifact_stdio_contract::load_example_effect(&start, GLTF_ANY_DOCUMENT_SCHEMA)];
        semio_plugin::with_authoring_identity!(|identity| semio_plugin::artifact_app_laws::load_published_documents(&mut app, &effects, &mut identity, scope.cx()).await).expect("the host loads the start document");
        let mut copied = None;
        for step in scenario["steps"].as_array().expect("steps") {
            let action = step["action"].as_str().expect("action");
            let names: Vec<String> = app.snapshot().expect("projection").document.nodes.iter().map(|node| node.name.clone().unwrap_or_default()).collect();
            let mut actions: Vec<(&str, Option<DslValue>)> = Vec::new();
            if let Some(selected) = step["select"].as_array() {
                let targets: Vec<serde_json::Value> = selected.iter().map(|name| serde_json::json!({"granularity": "entity", "id": format!("node-{}", names.iter().position(|entry| Some(entry.as_str()) == name.as_str()).expect("a named node"))})).collect();
                actions.push((semio_plugin::INTERACTION_SELECT_ACTION_ID, Some(DslValue::object([("domainId".to_string(), text(DOMAIN)), ("targets".to_string(), text(&serde_json::Value::Array(targets).to_string())), ("merge".to_string(), text("replace")), ("method".to_string(), text("pick"))]))));
            }
            actions.push((action, match action {
                "undo" | "redo" | "cut" | "copy" => None,
                "paste" => Some(DslValue::object([("fragment".to_string(), copied.clone().expect("a fragment"))])),
                _ => Some(DslValue::object([])),
            }));
            actions.push(("selectAll", Some(DslValue::object([("domainId".to_string(), text(DOMAIN))]))));
            for (action, args) in actions {
                let mut admitted = dispatch(&mut app, action, args, &meta, scope.cx()).await.unwrap_or_else(|failure| panic!("{action}: {failure:?}"));
                if matches!(action, "undo" | "redo" | "cut" | "copy" | "paste") {
                    admitted = semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app, admitted, scope.cx()).await.unwrap_or_else(|failure| panic!("{action}: {failure:?}"));
                }
                let receipt = semio_plugin::with_authoring_identity!(|identity| semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app, meta.instance_id, semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity, scope.cx()).await).unwrap_or_else(|failure| panic!("{action}: {failure:?}"));
                for effect in admitted.requested_effects.iter().cloned().chain(receipt.effects) {
                    if let semio_framework::kernel::Effect::ClipboardWrite { fragment } = effect {
                        copied = Some(fragment.to_value());
                    }
                }
            }
            let after: Vec<String> = app.snapshot().expect("projection").document.nodes.iter().map(|node| node.name.clone().unwrap_or_default()).collect();
            let interaction = app.interaction_state().await;
            let shown = interaction.selection.get(DOMAIN).map_or_else(Vec::new, |selection| selection.ids.clone());
            let concealed: Vec<&str> = after.iter().enumerate().filter(|(index, _)| !shown.contains(&format!("node-{index}"))).map(|(_, name)| name.as_str()).collect();
            assert_eq!(after.len(), step["count"].as_u64().expect("count") as usize, "{}: {step}", scenario["name"]);
            assert_eq!(serde_json::json!(concealed), step["concealed"], "{}: {step}", scenario["name"]);
        }
        semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app, semio_s_artifact_stdio_contract::testing::mounted_policy(), scope.cx()).expect("original caller paid app close");
    }
}

/// ↩️ Opening a file over an edited document is one undoable step: undo brings the edits back and redo the opened file.
#[semio_framework_async_macros::async_test]
async fn opening_a_file_over_edits_is_undone_back_to_the_edits() {
    use semio_framework_value::DslValue;
    use semio_plugin::PluginApp;
    let parse = |source: &[u8]| <GltfAnyEditor as ArtifactEditor>::decode_natural_file(source).expect("the document opens");
    let (start, opened) = (parse(br#"{"asset":{"version":"2.0"},"nodes":[{"name":"Start"}]}"#), br#"{"asset":{"version":"2.0"},"nodes":[{"name":"Opened"},{}]}"#);
    let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = semio_plugin::with_authoring_identity!(|identity| semio_plugin::artifact_app_laws::new_registered_app::<semio_plugin::EditorApp<GltfAnyEditor>, _>(async { semio_plugin::App { definition: create_gltf_any_editor(), examples: Vec::new() } }, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity).await);
    let meta = semio_plugin::artifact_app_laws::meta("local");
    let effects = vec![semio_s_artifact_stdio_contract::load_example_effect(&start, GLTF_ANY_DOCUMENT_SCHEMA)];
    semio_plugin::with_authoring_identity!(|identity| semio_plugin::artifact_app_laws::load_published_documents(&mut app, &effects, &mut identity, scope.cx()).await).expect("the host loads the start document");
    let text = |value: &str| DslValue::String(value.into());
    let payload = format!("data:application/octet-stream;base64,{}", semio_framework_io_base64::base64_standard_encode(opened));
    let steps = [
        ("gltfRenameEntity", Some(DslValue::object([("id".to_string(), text("node-0")), ("value".to_string(), text("Edited"))])), "Edited"),
        ("gltfImportFiles", Some(DslValue::object([("mode".to_string(), text("open")), ("name".to_string(), text("model.gltf")), ("payload".to_string(), text(&payload)), ("index".to_string(), DslValue::float(0.0)), ("total".to_string(), DslValue::float(1.0))])), "Opened"),
        ("undo", None, "Edited"),
        ("redo", None, "Opened"),
    ];
    for (action, args, shown) in steps {
        let mut admitted = dispatch(&mut app, action, args.clone(), &meta, scope.cx()).await.unwrap_or_else(|failure| panic!("{action}: {failure:?}"));
        if args.is_none() {
            admitted = semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app, admitted, scope.cx()).await.unwrap_or_else(|failure| panic!("{action}: {failure:?}"));
        }
        let receipt = semio_plugin::with_authoring_identity!(|identity| semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app, meta.instance_id, semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity, scope.cx()).await).unwrap_or_else(|failure| panic!("{action}: {failure:?}"));
        let effects: Vec<_> = admitted.requested_effects.iter().cloned().chain(receipt.effects).collect();
        semio_plugin::with_authoring_identity!(|identity| semio_plugin::artifact_app_laws::load_published_documents(&mut app, &effects, &mut identity, scope.cx()).await).unwrap_or_else(|failure| panic!("{action}: {failure:?}"));
        assert_eq!(app.snapshot().expect("projection").document.nodes[0].name.as_deref(), Some(shown), "after {action}");
    }
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app, semio_s_artifact_stdio_contract::testing::mounted_policy(), scope.cx()).expect("original caller paid app close");
}

/// 🧯️ Through the mounted job path: every corrupt file ends in a refusal that names it and frees the way for the next file.
#[semio_framework_async_macros::async_test]
async fn a_corrupt_file_is_refused_by_name_and_the_next_file_opens() {
    use semio_framework_value::DslValue;
    use semio_plugin::PluginApp;
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📂️natural/corrupt-files.json")).expect("fixture");
    let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = semio_plugin::with_authoring_identity!(|identity| semio_plugin::artifact_app_laws::new_registered_app::<semio_plugin::EditorApp<GltfAnyEditor>, _>(async { semio_plugin::App { definition: create_gltf_any_editor(), examples: Vec::new() } }, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity).await);
    let meta = semio_plugin::artifact_app_laws::meta("local");
    let text = |value: &str| DslValue::String(value.into());
    let open = |name: &str, base64: &str| Some(DslValue::object([("mode".to_string(), text("open")), ("name".to_string(), text(name)), ("payload".to_string(), text(&format!("data:application/octet-stream;base64,{base64}")))]));
    let initial = &fixture["initial"];
    let snapshot = <GltfAnyEditor as ArtifactEditor>::decode_natural_file(initial["text"].as_str().unwrap().as_bytes()).expect("the existing document opens");
    let effects = vec![semio_s_artifact_stdio_contract::load_example_effect(&snapshot, GLTF_ANY_DOCUMENT_SCHEMA)];
    semio_plugin::with_authoring_identity!(|identity| semio_plugin::artifact_app_laws::load_published_documents(&mut app, &effects, &mut identity, scope.cx()).await).expect("the host mounts the existing document");
    let next = &fixture["next"];
    let next_bytes = semio_framework_io_base64::base64_standard_encode(next["text"].as_str().unwrap().as_bytes());
    let mut previous_node = initial["node"].as_str();
    for case in fixture["refused"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let refused = match dispatch(&mut app, "gltfImportFiles", open(name, case["bytes"].as_str().unwrap()), &meta, scope.cx()).await {
            Err(failure) => failure.primary_fault().cloned(),
            Ok(_) => semio_plugin::with_authoring_identity!(|identity| semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app, meta.instance_id, semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity, scope.cx()).await).err().and_then(|failure| failure.contained_fault()),
        };
        let fault = refused.unwrap_or_else(|| panic!("{name}: not refused"));
        if let Some(code) = case["code"].as_str() {
            assert_eq!(fault.code.as_str(), code, "{name}: {fault:?}");
        }
        assert_eq!(fault.param("file"), Some(name), "{name}: {}", fault.message);
        semio_plugin::with_authoring_identity!(|identity| semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app, meta.instance_id, semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity, scope.cx()).await).unwrap_or_else(|failure| panic!("{name}: the refused operation stays: {failure:?}"));
        assert_eq!(app.snapshot().expect("projection").document.nodes[0].name.as_deref(), previous_node, "after refusing {name}");
        let admitted = dispatch(&mut app, "gltfImportFiles", open(next["name"].as_str().unwrap(), &next_bytes), &meta, scope.cx()).await.unwrap_or_else(|failure| panic!("after {name}: {failure:?}"));
        let receipt = semio_plugin::with_authoring_identity!(|identity| semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app, meta.instance_id, semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity, scope.cx()).await).unwrap_or_else(|failure| panic!("after {name}: {failure:?}"));
        let effects: Vec<_> = admitted.requested_effects.iter().cloned().chain(receipt.effects).collect();
        semio_plugin::with_authoring_identity!(|identity| semio_plugin::artifact_app_laws::load_published_documents(&mut app, &effects, &mut identity, scope.cx()).await).unwrap_or_else(|failure| panic!("after {name}: {failure:?}"));
        assert_eq!(app.snapshot().expect("projection").document.nodes[0].name.as_deref(), next["node"].as_str(), "after {name}");
        previous_node = next["node"].as_str();
    }
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app, semio_s_artifact_stdio_contract::testing::mounted_policy(), scope.cx()).expect("original caller paid app close");
}


#[test]
fn source_preflight_counts_serialized_strings_without_false_refusal() {
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::{GltfBuffer, GltfImage, GltfNode};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️source-name-admission.json")).unwrap();
    assert_eq!(fixture["limit"].as_u64().unwrap() as usize, editing::SNAPSHOT_SOURCE_TEXT_MAXIMUM_BYTES);
    for case in fixture["cases"].as_array().unwrap() {
        let name=case["prefix"].as_str().unwrap_or("").to_owned()+&case["unit"].as_str().unwrap().repeat(case["repeat"].as_u64().unwrap() as usize);
        let mut snapshot=GltfSnapshot::default();
        snapshot.document.nodes=(0..case["nodes"].as_u64().unwrap()).map(|_| GltfNode { name:Some(name.clone()), ..Default::default() }).collect();
        let image_count=case["images"].as_u64().unwrap_or(0) as usize;
        let buffer_count=case["buffers"].as_u64().unwrap_or(0) as usize;
        snapshot.document.images=(0..image_count).map(|_| GltfImage { uri:Some(name.clone()), ..Default::default() }).collect();
        snapshot.document.buffers=(0..buffer_count).map(|_| GltfBuffer { byte_length:0, uri:Some(name.clone()), name:None, extensions:None, extras:None }).collect();
        let admitted=case["admitted"].as_bool().unwrap();
        assert_eq!(gltf_source_preflight(&snapshot),admitted,"{}",case["name"]);
        let editable=case["editable"].as_bool().unwrap();
        let args=semio_framework_value::DslValue::object([("splices".into(),semio_framework_value::DslValue::String("[]".into()))]);
        let applied=spliced_source_snapshot(&args,&snapshot);
        assert_eq!(applied.is_ok(),editable,"{}",case["name"]);
        if editable {
            let source=editing::snapshot_edit_source(&snapshot);
            assert!(source.len()>=name.len()*(snapshot.document.nodes.len()+image_count+buffer_count),"{}",case["name"]);
            assert_eq!(applied.unwrap(),snapshot,"{}",case["name"]);
        }
    }
}

#[test]
fn source_applies_the_output_limit_to_nested_metadata() {
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfJson;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️source-metadata-admission.json")).unwrap();
    assert_eq!(fixture["limit"].as_u64().unwrap() as usize, editing::SNAPSHOT_SOURCE_TEXT_MAXIMUM_BYTES);
    for case in fixture["cases"].as_array().unwrap() {
        let text = case["unit"].as_str().unwrap().repeat(case["repeat"].as_u64().unwrap() as usize);
        let mut metadata = GltfJson::String(text);
        for _ in 0..case["depth"].as_u64().unwrap() {
            metadata = GltfJson::Object(vec![("child".into(), metadata)]);
        }
        let mut snapshot = GltfSnapshot::default();
        snapshot.document.extras = Some(metadata);
        if case["conversionRefused"].as_bool() == Some(true) {
            use semio_framework_value::{DslValue, NativeEncodeControl, ToValue as _, ValueRefusalKind};
            let limit = editing::SNAPSHOT_SOURCE_TEXT_MAXIMUM_BYTES;
            let mut observe = |_| true;
            let mut control = NativeEncodeControl::new(limit * std::mem::size_of::<DslValue>(), &mut observe);
            let error = snapshot.to_value_controlled(&mut control).unwrap_err();
            assert_eq!(error.kind, ValueRefusalKind::OwnershipLimit);
            assert!(control.owned_bytes() < limit, "oversized metadata was copied");
        }
        let result = gltf_source_text(&snapshot);
        let expected = case["expectEditable"].as_bool().unwrap();
        assert_eq!(result.is_some(), expected, "{}", case["name"]);
        let args = semio_framework_value::DslValue::object([("splices".into(), semio_framework_value::DslValue::String("[]".into()))]);
        let applied = spliced_source_snapshot(&args, &snapshot);
        assert_eq!(applied.is_ok(), expected, "{}", case["name"]);
        if let Some(result) = result {
            assert_eq!(result, editing::snapshot_edit_source(&snapshot));
            assert_eq!(applied.unwrap(), snapshot);
        }
    }
}

#[test]
fn source_preserves_flattened_camera_projection_and_optional_members() {
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::read_gltf_document;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️source-camera-parity.json")).unwrap();
    for case in fixture.as_array().unwrap() {
        let wire = serde_json::to_vec(&serde_json::json!({ "asset": { "version": "2.0" }, "cameras": [case["camera"].clone()] })).unwrap();
        let document = read_gltf_document(&wire).unwrap();
        let snapshot = GltfSnapshot { document, ..GltfSnapshot::default() };
        let source = gltf_source_text(&snapshot).expect("camera snapshot should be editable");
        assert_eq!(source, editing::snapshot_edit_source(&snapshot));
        let parsed = semio_framework_pack_json::parse(&source, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let camera = parsed.get("document").unwrap().get("cameras").unwrap().as_array().unwrap()[0].as_object().unwrap();
        let keys: Vec<_> = camera.iter().map(|(key, _)| key).collect();
        let expected: Vec<_> = case["keys"].as_array().unwrap().iter().map(|key| key.as_str().unwrap()).collect();
        assert_eq!(keys, expected);
        if case["name"] == "perspective" {
            assert!(camera.get("extras").is_some_and(semio_framework_pack_json::Value::is_null));
        }
        let args = semio_framework_value::DslValue::object([("splices".into(), semio_framework_value::DslValue::String("[]".into()))]);
        assert_eq!(spliced_source_snapshot(&args, &snapshot).unwrap(), snapshot);
    }
}

#[test]
fn source_apply_enforces_asset_version_compatibility() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🎞️retained-import/🧾️wire-receive/🧪️tests/asset-version.json")).unwrap();
    let snapshot = GltfSnapshot::default();
    let before = gltf_source_text(&snapshot).unwrap();
    for case in fixture.as_array().unwrap() {
        let version = case["prefix"].as_str().unwrap().repeat(case["repeat"].as_u64().unwrap() as usize)
            + case["suffix"].as_str().unwrap();
        let mut asset = serde_json::json!({ "version": version });
        if let Some(minimum) = case["minimum"].as_str() {
            asset["minVersion"] = serde_json::Value::String(minimum.to_owned());
        }
        let mut edited: serde_json::Value = serde_json::from_str(&before).unwrap();
        edited["document"]["asset"] = asset;
        let changes = serde_json::json!([{ "offset": 0, "delete": before.chars().count(), "insert": serde_json::to_string(&edited).unwrap() }]);
        let args = semio_framework_value::DslValue::object([("splices".into(), semio_framework_value::DslValue::String(changes.to_string()))]);
        let applied = spliced_source_snapshot(&args, &snapshot);
        assert_eq!(applied.is_ok(), case["accept"].as_bool().unwrap(), "{}", case["name"]);
    }
}

#[test]
fn opaque_glb_does_not_overwrite_the_natural_file() {
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::parse_gltf_document;
    let mut snapshot = parse_gltf_document(br#"{"asset":{"version":"2.0"}}"#).unwrap();
    assert!(<GltfAnyEditor as ArtifactEditor>::encode_natural_file(&snapshot).is_ok());
    snapshot.omitted_opaque_glb_chunks = true;
    assert!(<GltfAnyEditor as ArtifactEditor>::encode_natural_file(&snapshot).is_err());
    let tool = "gltfExportCopy";
    assert!(GLTF_ANY_RETAINED_TOOL_IDS.contains(&tool));
    assert!(gltf_document_tool_ids().contains(&tool));
    let contract = GLTF_ANY_PUBLICATION_CONTRACTS.iter().find(|contract| contract.tool_id == tool).expect("copy runs through the editor host");
    assert!(matches!(contract.lanes, [ArtifactToolPublicationLane::HostOnly]));
}
