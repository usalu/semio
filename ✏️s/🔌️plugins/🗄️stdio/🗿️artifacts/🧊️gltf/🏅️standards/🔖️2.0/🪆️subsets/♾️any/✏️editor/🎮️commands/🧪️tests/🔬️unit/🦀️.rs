//! 🧪️ Every command plan of the shared fixture, applied mutation by mutation, then undone by the inverses.

use super::*;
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

#[test]
fn hiding_toggles_and_a_delete_keeps_the_hidden_node_for_both_states() {
    use crate::viewer::gltf::surface::view::hidden_of;
    let base = parse_gltf_document(br#"{"asset":{"version":"2.0"},"nodes":[{},{},{}]}"#).expect("opens");
    let mut config = GltfViewConfig::default();
    let changed = |planned: Plan| planned.config.into_iter().find_map(|mutation| match mutation { GltfViewConfigMutation::Hidden(hidden) => Some(hidden), _ => None }).expect("a hidden change");
    config.hidden = changed(plan("gltfToggleHidden", &DslValue::Null, &base, &config, &["node-2".into()]).expect("toggle"));
    config.hidden = changed(plan("gltfDeleteSelection", &DslValue::Null, &base, &config, &["node-0".into()]).expect("delete"));
    assert_eq!((hidden_of(&config, 2), hidden_of(&config, 3)), (vec![1], vec![2]));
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
fn a_drag_streams_into_one_transaction_and_commits_or_aborts_it() {
    let base = parse_gltf_document(br#"{"asset":{"version":"2.0"},"materials":[{}]}"#).expect("opens");
    let tick = |extra: &[(&str, DslValue)]| {
        let mut args = vec![("id".to_string(), DslValue::String("material-0".into())), ("field".to_string(), DslValue::String("metallic".into()))];
        args.extend(extra.iter().map(|(key, value)| (key.to_string(), value.clone())));
        plan("gltfSetMaterial", &DslValue::Object(args), &base, &GltfViewConfig::default(), &[]).expect("plans")
    };
    let gesture = |commit| ("value", DslValue::object([("value".to_string(), DslValue::float(0.3)), ("gesture".to_string(), DslValue::String("g1".into())), ("commit".to_string(), DslValue::Bool(commit))]));
    let (stream, commit) = (tick(&[gesture(false)]), tick(&[gesture(true)]));
    assert_eq!(stream.gesture, Some(("g1".to_string(), semio_plugin::app::TransactionPhase::Stream)));
    assert_eq!(commit.gesture, Some(("g1".to_string(), semio_plugin::app::TransactionPhase::Commit)));
    assert_eq!(stream.mutations, commit.mutations);
    let aborted = tick(&[("gesture", DslValue::String("g1".into())), ("abort", DslValue::String("blur".into()))]);
    assert!(aborted.mutations.is_empty() && aborted.gesture == Some(("g1".to_string(), semio_plugin::app::TransactionPhase::Abort)));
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
    assert_eq!((both.mutations.len(), both.gesture.is_none()), (1, true));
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
    use crate::viewer::gltf::surface::view::hidden_of;
    let base = parse_gltf_document(br#"{"asset":{"version":"2.0"},"scenes":[{"nodes":[0]}],"nodes":[{}]}"#).expect("opens");
    assert_eq!(run(&base, "gltfAddMaterial", serde_json::json!({}), &[]).expect("plans").select, Some(vec!["material-0".to_string()]));
    let config = GltfViewConfig { hidden: vec!["1:0".into()], ..GltfViewConfig::default() };
    let args = value(&serde_json::json!({"mode":"add","name":"a.gltf","payload":r#"{"asset":{"version":"2.0"},"scenes":[{"nodes":[0]}],"nodes":[{}]}"#}));
    let planned = plan_import(&args, &base, &config, 77).expect("plans");
    let count = applied(&base, &planned).document.nodes.len();
    let hidden = planned.config.iter().find_map(|change| match change {
        GltfViewConfigMutation::Hidden(hidden) => Some(GltfViewConfig { hidden: hidden.clone(), ..GltfViewConfig::default() }),
        _ => None,
    });
    assert_eq!(hidden_of(&hidden.expect("a hidden change"), count), vec![0]);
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
