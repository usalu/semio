//! 🧪️ Every command plan of the shared fixture, applied mutation by mutation, then undone by the inverses.

use semio_framework_value::DslValue;
use semio_os_kernel as protocol;
use semio_plugin::Fault;
use semio_s_artifact_stdio_gltf_editor::{editor::gltf::commands::{self, hex_of_linear, linear_of_hex, node_fields, Plan, COMMANDS, VIEW_COMMANDS}, viewer::gltf::surface::config::{GltfViewConfig, GltfViewConfigMutation}};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::*;
use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::mutations::{composite, GltfMutation};

fn plan(tool: &str, args: &DslValue, snapshot: &GltfSnapshot, config: &GltfViewConfig, selected: &[String]) -> Result<Plan, Fault> {
    commands::plan(tool, args, snapshot, config, selected, "test-document")
}

fn plan_import(args: &DslValue, snapshot: &GltfSnapshot, config: &GltfViewConfig, instance: u32) -> Result<Plan, Fault> {
    commands::plan_import(args, snapshot, config, instance, "test-document")
}
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::parse_gltf_document;

fn value(json: &serde_json::Value) -> DslValue {
    semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&json.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("json"))
}

#[test]
fn each_command_plans_applicable_mutations_with_the_fixture_result() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).expect("fixture");
    let base = parse_gltf_document(fixture["document"].to_string().as_bytes()).expect("opens");
    for case in fixture["cases"].as_array().expect("cases") {
        let tool = case["tool"].as_str().expect("tool");
        let selected: Vec<String> = serde_json::from_value(case["selected"].clone()).expect("selected");
        let planned = plan(tool, &value(&case["args"]), &base, &GltfViewConfig::default(), &selected).unwrap_or_else(|fault| panic!("{tool}: {fault:?}"));
        let mut after = base.clone();
        for mutation in &planned.mutations {
            assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut after, mutation).messages().is_empty(), "{tool}: {mutation:?}");
        }
        if let Some(names) = case.get("names") {
            assert_eq!(&serde_json::json!(after.document.nodes.iter().map(|node| node.name.clone().unwrap_or_default()).collect::<Vec<_>>()), names, "{tool}");
        }
        if let Some(translations) = case.get("translations") {
            let shown: Vec<[f64; 3]> = after.document.nodes.iter().map(|node| node_fields(node)[0]).collect();
            let expected: Vec<[f64; 3]> = serde_json::from_value(translations.clone()).expect("translations");
            assert!(shown.len() == expected.len() && shown.iter().zip(&expected).all(|(a, b)| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-9)), "{tool}: {shown:?}");
        }
        if let Some(materials) = case.get("materials") {
            assert_eq!(after.document.materials.len() as u64, materials.as_u64().expect("count"), "{tool}");
        }
    }
}

#[test]
fn every_command_has_both_languages_and_is_planned() {
    let base = parse_gltf_document(br#"{"asset":{"version":"2.0"}}"#).expect("opens");
    for command in COMMANDS.iter().chain(VIEW_COMMANDS) {
        assert!([command.name.0, command.name.1, command.description.0, command.description.1].iter().all(|text| !text.is_empty()), "{}", command.id);
        if let Err(fault) = plan(command.id, &DslValue::Null, &base, &GltfViewConfig::default(), &[]) {
            assert!(!format!("{fault:?}").contains("unknown command"), "{}", command.id);
        }
    }
}

fn animation_fixture_snapshot(case: &serde_json::Value) -> GltfSnapshot {
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::b64_encode;

    let times: Vec<f32> = serde_json::from_value(case["times"].clone()).expect("times");
    let values: Vec<f32> = serde_json::from_value(case["values"].clone()).expect("values");
    let components = case["components"].as_u64().expect("components") as usize;
    let bytes: Vec<u8> = times.iter().chain(&values).flat_map(|value| value.to_le_bytes()).collect();
    let document = serde_json::json!({
        "asset": { "version": "2.0" },
        "nodes": [{}, {}],
        "buffers": [{ "byteLength": bytes.len(), "uri": format!("data:application/octet-stream;base64,{}", b64_encode(&bytes)) }],
        "bufferViews": [
            { "buffer": 0, "byteLength": times.len() * 4 },
            { "buffer": 0, "byteOffset": times.len() * 4, "byteLength": values.len() * 4 }
        ],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "type": "SCALAR", "count": times.len(), "min": [times[0]], "max": [times[times.len() - 1]] },
            { "bufferView": 1, "componentType": 5126, "type": case["kind"], "count": values.len() / components }
        ],
        "animations": [{
            "samplers": [
                { "input": 0, "output": 1, "interpolation": case["from"] },
                { "input": 0, "output": 1, "interpolation": case["from"] }
            ],
            "channels": [
                { "sampler": 0, "target": { "node": 0, "path": case["path"] } },
                { "sampler": 1, "target": { "node": 1, "path": case["path"] } }
            ]
        }]
    });
    parse_gltf_document(document.to_string().as_bytes()).expect("opens")
}

#[test]
fn animation_interpolation_repacks_keys_without_rewriting_shared_samples() {
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::decode_accessor;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/⏯️.json")).expect("fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let values = serde_json::from_value::<Vec<f32>>(case["values"].clone()).expect("values");
        let mut snapshot = animation_fixture_snapshot(case);
        let args = value(&serde_json::json!({"id": "animation-0", "field": "interpolation", "row": 0, "value": case["to"]}));
        let planned = plan("gltfSetProperty", &args, &snapshot, &GltfViewConfig::default(), &[]);
        if case["expected"].is_null() {
            assert!(planned.is_err(), "{case}");
            continue;
        }
        for mutation in &planned.unwrap_or_else(|fault| panic!("{case}: {fault:?}")).mutations {
            assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut snapshot, mutation).messages().is_empty(), "{case}");
        }
        let samplers = &snapshot.document.animations[0].samplers;
        assert_eq!((samplers[0].input, samplers[1].output), (0, 1), "{case}");
        assert_ne!(samplers[0].output, samplers[1].output, "{case}");
        let read = |index| decode_accessor(&snapshot.document, &snapshot.buffers, index).expect("reads").components.into_iter().map(|value| value as f32).collect::<Vec<_>>();
        assert_eq!(read(samplers[1].output), values, "{case}");
        assert_eq!(read(samplers[0].output), serde_json::from_value::<Vec<f32>>(case["expected"].clone()).expect("expected output"), "{case}");
    }
}

#[test]
fn dense_float_view_reads_only_the_requested_strided_components() {
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::{b64_encode, GltfFloatAccessorView};

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/⏯️.json")).expect("fixture");
    let record = &fixture["positionView"];
    let stored: Vec<f32> = serde_json::from_value(record["storedFloats"].clone()).expect("stored data");
    let positions: Vec<f64> = serde_json::from_value(record["positions"].clone()).expect("positions");
    let bytes: Vec<u8> = stored.into_iter().flat_map(f32::to_le_bytes).collect();
    let document = serde_json::json!({
        "asset": { "version": "2.0" },
        "buffers": [{ "byteLength": bytes.len(), "uri": format!("data:application/octet-stream;base64,{}", b64_encode(&bytes)) }],
        "bufferViews": [{ "buffer": 0, "byteLength": bytes.len(), "byteStride": record["byteStride"], "target": 34962 }],
        "accessors": [{ "bufferView": 0, "componentType": 5126, "type": "VEC3", "count": positions.len() / 3 }]
    });
    let snapshot = parse_gltf_document(document.to_string().as_bytes()).expect("opens");
    let view = GltfFloatAccessorView::open(&snapshot.document, &snapshot.buffers, 0).expect("views the strided data");
    assert_eq!(view.component(3), Some(4.0));
    assert_eq!((0..positions.len()).map(|index| view.component(index).expect("value")).collect::<Vec<_>>(), positions);
    assert!(view.component(positions.len()).is_none());
}

#[test]
fn animation_keyframe_edits_preserve_the_other_sampler_and_validate_samples() {
    use protocol::ColdMutation;
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::decode_accessor;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/⏯️.json")).expect("fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let Some(edits) = case["edits"].as_array() else { continue };
        let base = animation_fixture_snapshot(case);
        let fixture_values = |record: &serde_json::Value, field: &str| {
            serde_json::from_value::<Vec<f32>>(record[field].clone()).expect("expected samples")
        };
        let view = composite::view_animation_keyframes(&base, 0, 0).expect("views the original track");
        let times = fixture_values(case, "times");
        for (index, time) in times.iter().enumerate() {
            assert_eq!(view.time(index), Some(f64::from(*time)));
        }
        for edit in edits {
            let mut args = edit.as_object().expect("edit").clone();
            args.insert("id".into(), serde_json::json!("animation-0"));
            args.insert("row".into(), serde_json::json!(0));
            let planned = plan("gltfSetProperty", &value(&serde_json::Value::Object(args)), &base, &GltfViewConfig::default(), &[]);
            if edit["refused"] == true {
                assert!(planned.is_err(), "{edit}");
                continue;
            }
            let mut snapshot = base.clone();
            let mut undo = Vec::new();
            for mutation in &planned.unwrap_or_else(|fault| panic!("{edit}: {fault:?}")).mutations {
                undo.push(<GltfMutation as ColdMutation<GltfSnapshot>>::inverse(mutation, &snapshot).expect("inverse"));
                assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut snapshot, mutation).messages().is_empty(), "{edit}");
            }
            let samplers = &snapshot.document.animations[0].samplers;
            let (edited, original) = (&samplers[0], &samplers[1]);
            assert_eq!((original.input, original.output), (0, 1));
            assert_eq!(edited.interpolation, original.interpolation);
            let read = |index| decode_accessor(&snapshot.document, &snapshot.buffers, index).expect("reads").components.into_iter().map(|value| value as f32).collect::<Vec<_>>();
            assert_eq!(read(original.input), fixture_values(case, "times"));
            assert_eq!(read(original.output), fixture_values(case, "values"));
            assert_eq!(read(edited.input), fixture_values(edit, "times"));
            assert_eq!(read(edited.output), fixture_values(edit, "values"));
            let field = edit["field"].as_str().expect("field");
            let changes_time = matches!(field, "keyTime" | "keyDuplicate" | "keyRemove");
            assert_eq!(edited.input != original.input, changes_time, "{edit}");
            assert_eq!(edited.output != original.output, field != "keyTime", "{edit}");
            if changes_time {
                let times = fixture_values(edit, "times");
                let input = &snapshot.document.accessors[edited.input];
                assert_eq!(input.min, Some(vec![f64::from(times[0])]));
                assert_eq!(input.max, Some(vec![f64::from(times[times.len() - 1])]));
            }
            for mutation in undo.into_iter().rev().flatten() {
                assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut snapshot, &mutation).messages().is_empty(), "{edit}");
            }
            assert_eq!(snapshot, base, "{edit}");
        }
    }
}

#[test]
fn inspector_translation_preserves_the_node_matrix() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/📐️.json")).expect("fixture");
    let mut snapshot = parse_gltf_document(fixture["document"].to_string().as_bytes()).expect("opens");
    let expected: [f64; 16] = serde_json::from_value(fixture["expected"].clone()).expect("expected matrix");
    let edits = plan("gltfSetTransform", &value(&fixture["args"]), &snapshot, &GltfViewConfig::default(), &[]).expect("plans").mutations;
    assert_eq!(edits.len(), 1);
    for edit in edits {
        assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut snapshot, &edit).messages().is_empty());
    }
    let node = &snapshot.document.nodes[0];
    assert_eq!(node.matrix, Some(expected));
    assert_eq!((node.translation, node.rotation, node.scale), (None, None, None));
}

#[test]
fn camera_lens_fields_edit_and_round_trip_independently() {
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::export::encode_glb;
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::decode_glb;
    use semio_s_artifact_stdio_gltf_test_oracle::standards::v2_0::subsets::any::round_trip;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🎥️.json")).expect("fixture");
    let base = parse_gltf_document(fixture["document"].to_string().as_bytes()).expect("opens");
    for case in fixture["cases"].as_array().expect("cases") {
        let camera = case["camera"].as_u64().expect("camera index") as usize;
        let field = case["field"].as_str().expect("field");
        let args = value(&serde_json::json!({"id": format!("camera-{camera}"), "field": field, "value": case["value"]}));
        let planned = plan("gltfSetProperty", &args, &base, &GltfViewConfig::default(), &[]);
        if case["refused"] == true {
            assert!(planned.is_err(), "{case}");
            continue;
        }
        let mut edited = base.clone();
        for mutation in &planned.unwrap_or_else(|fault| panic!("{case}: {fault:?}")).mutations {
            assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut edited, mutation).messages().is_empty(), "{case}");
        }
        let expected = case["expected"].as_f64();
        let glb = encode_glb(&edited).expect("exports");
        let oracle = round_trip(&glb).expect("independent JSON and GLB readers accept the edit");
        let reopened = decode_glb(&oracle).expect("reopens");
        for snapshot in [&edited, &reopened] {
            let actual = match &snapshot.document.cameras[camera].projection {
                GltfCameraProjection::Perspective(lens) => lens.aspect_ratio,
                GltfCameraProjection::Orthographic(lens) => Some(lens.znear),
            };
            assert_eq!(actual, expected, "{case}");
        }
    }
}

fn changed_hidden(planned: Plan) -> Vec<String> {
    planned.config.into_iter().find_map(|mutation| match mutation { GltfViewConfigMutation::Hidden(hidden) => Some(hidden), _ => None }).expect("a hidden change")
}

/// 🧲️ Applies what the framework publishes beside the edit of `planned`.
fn followed(base: &GltfSnapshot, planned: &Plan, config: &mut GltfViewConfig) {
    use semio_plugin::ArtifactEditor;
    for change in semio_s_artifact_stdio_gltf_editor::editor::gltf::GltfAnyEditor::config_following_edit(base, &mut planned.mutations.iter(), config, "test-document") {
        let GltfViewConfigMutation::Nodes(nodes) = change else { panic!("only the lineage follows") };
        config.nodes = nodes;
    }
}

#[test]
fn hiding_toggles_and_a_delete_keeps_the_node_hidden() {
    use semio_s_artifact_stdio_gltf_editor::viewer::gltf::surface::view::hidden_of;
    let base = parse_gltf_document(br#"{"asset":{"version":"2.0"},"nodes":[{},{},{}]}"#).expect("opens");
    let mut config = GltfViewConfig::default();
    config.hidden = changed_hidden(plan("gltfToggleHidden", &DslValue::Null, &base, &config, &["node-2".into()]).expect("toggle"));
    followed(&base, &plan("gltfDeleteSelection", &DslValue::Null, &base, &config, &["node-0".into()]).expect("delete"), &mut config);
    assert_eq!(hidden_of(&config, "test-document", 2), vec![1]);
}

#[test]
fn hex_colours_convert_like_three_and_reach_the_material() {
    let linear = linear_of_hex("#336699").expect("colour");
    assert!(linear.iter().zip([0.033104766570885055, 0.13286832154414627, 0.31854677812509186]).all(|(a, b)| (a - b).abs() < 1e-6), "{linear:?}");
    assert_eq!(hex_of_linear(linear), "#336699");
    let base = parse_gltf_document(br#"{"asset":{"version":"2.0"},"materials":[{}]}"#).expect("opens");
    for (field, value) in [("baseColor", "#336699"), ("metallic", "0.25"), ("roughness", "0.5"), ("emissive", "#336699"), ("name", "Steel")] {
        let args = semio_framework_value::DslValue::object([("id".to_string(), DslValue::String("material-0".into())), ("field".to_string(), DslValue::String(field.into())), ("value".to_string(), DslValue::String(value.into()))]);
        let planned = plan("gltfSetMaterial", &args, &base, &GltfViewConfig::default(), &[]).expect("plans");
        let mut after = base.clone();
        planned.mutations.iter().for_each(|mutation| assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut after, mutation).messages().is_empty(), "{field}"));
        assert_ne!(after.document.materials, base.document.materials, "{field}");
    }
}

#[test]
fn removing_unused_takes_the_materials_of_meshes_it_removes_and_an_empty_far_plane_means_infinite() {
    let base = parse_gltf_document(br#"{"asset":{"version":"2.0"},"materials":[{}],"meshes":[{"primitives":[{"attributes":{},"material":0}]}],"cameras":[{"type":"perspective","perspective":{"yfov":1,"znear":0.1,"zfar":10}}],"nodes":[{"camera":0}]}"#).expect("opens");
    let apply = |planned: Plan| {
        let mut after = base.clone();
        planned.mutations.iter().for_each(|mutation| assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut after, mutation).messages().is_empty(), "{mutation:?}"));
        after
    };
    let cleaned = apply(plan("gltfCleanUnused", &DslValue::Null, &base, &GltfViewConfig::default(), &[]).expect("plans"));
    assert!(cleaned.document.meshes.is_empty() && cleaned.document.materials.is_empty());
    let args = DslValue::object([("id".to_string(), DslValue::String("camera-0".into())), ("field".to_string(), DslValue::String("zfar".into())), ("value".to_string(), DslValue::String(String::new()))]);
    let changed = apply(plan("gltfSetProperty", &args, &base, &GltfViewConfig::default(), &[]).expect("plans"));
    assert!(matches!(&changed.document.cameras[0].projection, GltfCameraProjection::Perspective(lens) if lens.zfar.is_none()));
}

#[test]
fn colour_fields_convert_exactly_both_ways_and_like_three() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🎨️.json")).expect("fixture");
    for colour in fixture.as_array().expect("colours") {
        let hex = colour["hex"].as_str().expect("hex");
        let linear = linear_of_hex(hex).expect("colour");
        assert!(linear.iter().enumerate().all(|(at, value)| (value - colour["linear"][at].as_f64().expect("number")).abs() < 1e-6), "{hex}");
    }
    for byte in 0..=255_u32 {
        let hex = format!("#{byte:02x}{:02x}{byte:02x}", 255 - byte);
        assert_eq!(hex_of_linear(linear_of_hex(&hex).expect("colour")), hex);
    }
}

#[test]
fn an_extension_slider_declares_the_extension_once_and_applies() {
    let base = parse_gltf_document(br#"{"asset":{"version":"2.0"},"materials":[{}]}"#).expect("opens");
    let mut after = base.clone();
    for field in ["clearcoat", "clearcoatRoughness"] {
        let args = DslValue::object([("id".to_string(), DslValue::String("material-0".into())), ("field".to_string(), DslValue::String(field.into())), ("value".to_string(), DslValue::float(0.5))]);
        let planned = plan("gltfSetMaterial", &args, &after, &GltfViewConfig::default(), &[]).expect("plans");
        planned.mutations.iter().for_each(|mutation| assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut after, mutation).messages().is_empty(), "{mutation:?}"));
    }
    assert_eq!(after.document.extensions_used, vec!["KHR_materials_clearcoat".to_string()]);
}

fn applied(base: &GltfSnapshot, planned: &Plan) -> GltfSnapshot {
    let mut after = base.clone();
    planned.mutations.iter().for_each(|mutation| assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut after, mutation).messages().is_empty(), "{mutation:?}"));
    after
}

fn run(base: &GltfSnapshot, tool: &str, args: serde_json::Value, selected: &[&str]) -> Result<Plan, Fault> {
    plan(tool, &value(&args), base, &GltfViewConfig::default(), &selected.iter().map(|id| id.to_string()).collect::<Vec<_>>())
}

fn close(found: [f64; 3], expected: [f64; 3]) {
    assert!(found.iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-9), "{found:?} {expected:?}");
}

#[test]
fn a_gizmo_drag_writes_local_transforms_from_the_z_up_delta() {
    let base = parse_gltf_document(br#"{"asset":{"version":"2.0"},"scenes":[{"nodes":[0,2,3]}],"nodes":[{"scale":[2,3,4],"children":[1]},{},{"matrix":[1,0,0,0,0,1,0,0,0,0,1,0,7,0,0,1]},{}]}"#).expect("opens");
    let moved = applied(&base, &run(&base, "translateSelection", serde_json::json!({"mode":"object","ids":["node-1"],"dx":2,"dy":-4,"dz":3}), &[]).expect("plans"));
    close(node_fields(&moved.document.nodes[1])[0], [1.0, 1.0, 1.0]);
    let kept = applied(&base, &run(&base, "translateSelection", serde_json::json!({"dx":1,"dy":0,"dz":0}), &["node-2"]).expect("plans"));
    assert!(kept.document.nodes[2].translation.is_none() && kept.document.nodes[2].matrix.is_some_and(|matrix| matrix[12] == 8.0));
    let both = run(&base, "translateSelection", serde_json::json!({"dx":1,"dy":0,"dz":0}), &["node-0", "node-1"]).expect("plans");
    assert_eq!(both.mutations.len(), 1);
    let turned = applied(&base, &run(&base, "rotateSelection", serde_json::json!({"ax":0,"ay":0,"az":1,"angle":std::f64::consts::FRAC_PI_2}), &["node-3"]).expect("plans"));
    let half = std::f64::consts::FRAC_1_SQRT_2;
    let rotation = turned.document.nodes[3].rotation.expect("rotation");
    assert!(rotation.iter().zip([0.0, half, 0.0, half]).all(|(a, b)| (a - b).abs() < 1e-9), "{rotation:?}");
}

#[test]
fn texture_numbers_keep_the_binding_and_refuse_what_is_no_number() {
    let base = parse_gltf_document(br#"{"asset":{"version":"2.0"},"images":[{"uri":"a.png"}],"textures":[{"source":0},{"source":0}],"materials":[{"occlusionTexture":{"index":0,"texCoord":1}}],"meshes":[{"primitives":[{"attributes":{},"material":0}]}]}"#).expect("opens");
    let texture = |text: &str| run(&base, "gltfSetTexture", serde_json::json!({"id":"material-0","slot":"occlusion","value":text}), &[]);
    let rebound = applied(&base, &texture("1").expect("plans"));
    assert!(rebound.document.materials[0].occlusion_texture.as_ref().is_some_and(|info| info.index == 1 && info.tex_coord == 1));
    assert!(applied(&base, &texture(" ").expect("plans")).document.materials[0].occlusion_texture.is_none());
    for wrong in ["abc", "-1", "1.7"] {
        assert!(texture(wrong).is_err(), "{wrong}");
    }
    let cleared = applied(&base, &run(&base, "gltfAssignMaterial", serde_json::json!({"mesh":"0","primitive":"0","value":""}), &[]).expect("plans"));
    assert_eq!(cleared.document.meshes[0].primitives[0].material, None);
    assert!(run(&base, "gltfAssignMaterial", serde_json::json!({"id":"material-0"}), &[]).is_err());
}

#[test]
fn a_new_material_is_selected_and_an_import_into_the_scene_keeps_nodes_hidden() {
    use semio_s_artifact_stdio_gltf_editor::viewer::gltf::surface::view::hidden_of;
    let base = parse_gltf_document(br#"{"asset":{"version":"2.0"},"scenes":[{"nodes":[0]}],"nodes":[{}]}"#).expect("opens");
    assert_eq!(run(&base, "gltfAddMaterial", serde_json::json!({}), &[]).expect("plans").select, Some(vec!["material-0".to_string()]));
    let mut config = GltfViewConfig::default();
    config.hidden = changed_hidden(plan("gltfToggleHidden", &DslValue::Null, &base, &config, &["node-0".into()]).expect("toggle"));
    let args = value(&serde_json::json!({"mode":"add","name":"a.gltf","payload":r#"{"asset":{"version":"2.0"},"scenes":[{"nodes":[0]}],"nodes":[{}]}"#}));
    let planned = plan_import(&args, &base, &config, 77).expect("plans");
    let count = applied(&base, &planned).document.nodes.len();
    followed(&base, &planned, &mut config);
    assert_eq!(hidden_of(&config, "test-document", count), vec![0]);
}

#[test]
fn a_drop_between_rows_orders_siblings_instead_of_nesting() {
    let base = parse_gltf_document(br#"{"asset":{"version":"2.0"},"scenes":[{"nodes":[0,1,2]}],"nodes":[{},{},{}]}"#).expect("opens");
    for (position, expected) in [("before", [2, 0, 1]), ("after", [0, 2, 1])] {
        let target = "node-0";
        let after = applied(&base, &run(&base, "gltfReparentNode", serde_json::json!({"id":"node-2","targetId":target,"dropPosition":position}), &[]).expect("plans"));
        assert_eq!(after.document.scenes[0].nodes, expected);
    }
}

#[test]
fn scene_creation_makes_scene_less_documents_editable() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🎬️.json")).unwrap();
    let base = parse_gltf_document(fixture["document"].to_string().as_bytes()).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let planned = plan(case["tool"].as_str().unwrap(), &DslValue::Null, &base, &GltfViewConfig::default(), &[]).unwrap();
        let mut after = base.clone();
        for mutation in &planned.mutations { assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut after, mutation).messages().is_empty()); }
        assert_eq!(after.document.scene, Some(0));
        assert_eq!(after.document.nodes.len(), case["nodes"].as_u64().unwrap() as usize);
        assert_eq!(serde_json::json!(after.document.scenes[0].nodes), case["roots"]);
        let glb = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::export::encode_glb(&after).unwrap();
        semio_s_artifact_stdio_gltf_test_oracle::standards::v2_0::subsets::any::round_trip(&glb).unwrap();
    }
}

#[test]
fn default_scene_can_switch_between_existing_scenes() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🎬️.json")).unwrap();
    let mut snapshot = parse_gltf_document(fixture["switch"]["document"].to_string().as_bytes()).unwrap();
    let mut config = GltfViewConfig { frame_epoch: 5.0, camera: vec![1.0; 7], ..GltfViewConfig::default() };
    for target in fixture["switch"]["sequence"].as_array().unwrap() {
        let scene = target.as_u64().unwrap() as usize;
        let args = value(&serde_json::json!({"id": format!("scene-{scene}")}));
        let planned = plan("gltfSetDefaultScene", &args, &snapshot, &config, &[]).unwrap();
        config.frame_epoch += 1.0;
        assert!(matches!(planned.config.as_slice(), [GltfViewConfigMutation::Camera(camera), GltfViewConfigMutation::FrameEpoch(epoch)] if camera.is_empty() && *epoch == config.frame_epoch));
        for mutation in &planned.mutations { assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut snapshot, mutation).messages().is_empty()); }
        assert_eq!(snapshot.document.scene, Some(scene));
        let glb = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::export::encode_glb(&snapshot).unwrap();
        let reopened = semio_s_artifact_stdio_gltf_test_oracle::standards::v2_0::subsets::any::round_trip(&glb).unwrap();
        assert_eq!(semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::decode_glb(&reopened).unwrap().document.scene, Some(scene));
        let unchanged = plan("gltfSetDefaultScene", &args, &snapshot, &config, &[]).unwrap();
        assert!(unchanged.mutations.is_empty() && unchanged.config.is_empty());
    }
}

fn floats(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Number(number) => serde_json::json!(number.as_f64()),
        serde_json::Value::Array(values) => values.into_iter().map(floats).collect(),
        serde_json::Value::Object(members) => members.into_iter().map(|(key, value)| (key, floats(value))).collect::<serde_json::Map<_, _>>().into(),
        other => other,
    }
}

fn written(snapshot: &GltfSnapshot) -> serde_json::Value {
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::export::serialize_gltf_document;
    floats(serde_json::from_slice(&serialize_gltf_document(snapshot)).expect("json"))
}

#[test]
fn extension_slot_variant_and_weight_edits_match_the_fixture_and_undo() {
    use protocol::ColdMutation;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🧩️.json")).expect("fixture");
    let base = parse_gltf_document(fixture["document"].to_string().as_bytes()).expect("opens");
    for case in fixture["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("name");
        let mut snapshot = base.clone();
        let mut undo = Vec::new();
        for step in case["steps"].as_array().expect("steps") {
            let planned = plan(step["tool"].as_str().expect("tool"), &value(&step["args"]), &snapshot, &GltfViewConfig::default(), &[]).unwrap_or_else(|fault| panic!("{name}: {fault:?}"));
            for mutation in &planned.mutations {
                undo.push(<GltfMutation as ColdMutation<GltfSnapshot>>::inverse(mutation, &snapshot).expect("inverse"));
                assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut snapshot, mutation).messages().is_empty(), "{name}: {mutation:?}");
            }
        }
        let mut expected = written(&base);
        for (key, patch) in case["patch"].as_object().expect("patch") {
            expected[key] = floats(patch.clone());
        }
        assert_eq!(written(&snapshot), expected, "{name}");
        for mutation in undo.into_iter().rev().flatten() {
            assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut snapshot, &mutation).messages().is_empty(), "{name}: {mutation:?}");
        }
        assert_eq!(written(&snapshot), written(&base), "{name}");
    }
}

#[test]
fn a_texture_image_is_saved_under_its_name_and_type() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🧩️.json")).expect("fixture");
    let base = parse_gltf_document(fixture["document"].to_string().as_bytes()).expect("opens");
    let planned = plan("gltfExportFile", &value(&serde_json::json!({"image": "0", "format": "glb"})), &base, &GltfViewConfig::default(), &[]).expect("plans");
    let [semio_plugin::Effect::DownloadMediaExport { filename, mime_type, data, .. }] = planned.effects.as_slice() else { panic!("expected one download") };
    assert_eq!((filename.as_str(), mime_type.as_str()), ("Red square.png", "image/png"));
    assert_eq!(fixture["document"]["images"][0]["uri"], format!("data:image/png;base64,{data}"));
}

#[test]
fn an_opaque_glb_requires_an_explicit_copy_export() {
    let source = br#"{"asset":{"version":"2.0"}}"#;
    let mut snapshot = parse_gltf_document(source).unwrap();
    let config = GltfViewConfig::default();
    let default = value(&serde_json::json!({"format": "glb"}));
    assert!(plan("gltfExportFile", &default, &snapshot, &config, &[]).is_ok());

    snapshot.omitted_opaque_glb_chunks = true;
    assert!(plan("gltfExportFile", &default, &snapshot, &config, &[]).is_err());
    for (format, expected) in [("glb", "model/gltf-binary"), ("gltf", "model/gltf+json")] {
        let copy = value(&serde_json::json!({"format": format}));
        let planned = plan("gltfExportCopy", &copy, &snapshot, &config, &[]).unwrap();
        let [semio_plugin::Effect::DownloadMediaExport { mime_type, .. }] = planned.effects.as_slice() else { panic!("expected an export") };
        assert_eq!(mime_type, expected);
    }
}
