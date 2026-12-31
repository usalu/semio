//! 🧪️ Transform clip creation and deletion use the shared fixture and the independent glTF reader.
use semio_framework_value::DslValue;
use semio_os_kernel as protocol;
use semio_s_artifact_stdio_gltf_editor::{editor::gltf::commands::plan, viewer::gltf::surface::config::GltfViewConfig};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::{GltfAnimationPath, GltfSnapshot};
use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::mutations::GltfMutation;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::{decode_accessor, export::encode_glb, import::parse_gltf_document};

#[test]
fn creates_valid_translation_animation_from_selected_node() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧬️schema/🧬️mutations/🧩️composite/🎞️animation/🔣️fixture.json")).unwrap();
    let base = parse_gltf_document(br#"{"asset":{"version":"2.0"},"nodes":[{}]}"#).unwrap();
    let args_of = |args: &serde_json::Value| semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&args.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
    let args = args_of(&serde_json::json!({"x": fixture["end"][0], "y": fixture["end"][1], "z": fixture["end"][2], "duration": fixture["duration"]}));
    let planned = plan("gltfAddTranslationAnimation", &args, &base, &GltfViewConfig::default(), &["node-0".into()], "test").unwrap();
    let mut state = base.clone();
    for edit in &planned.mutations { assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut state, edit).messages().is_empty()); }
    let clip = &state.document.animations[0];
    let times = decode_accessor(&state.document, &state.buffers, clip.samplers[0].input).unwrap().components;
    assert_eq!(times, serde_json::from_value::<Vec<f64>>(fixture["times"].clone()).unwrap());
    let glb = encode_glb(&state).unwrap();
    semio_s_artifact_stdio_gltf_test_oracle::standards::v2_0::subsets::any::round_trip(&glb).expect("independent reader accepts animation");
    assert!(plan("gltfAddTranslationAnimation", &DslValue::Null, &base, &GltfViewConfig::default(), &[], "test").is_err());
    for args in fixture["refused"].as_array().unwrap() {
        assert!(plan("gltfAddTranslationAnimation", &args_of(args), &base, &GltfViewConfig::default(), &["node-0".into()], "test").is_err(), "{args}");
    }
}

#[test]
fn rotation_and_scale_clips_round_trip_and_can_be_deleted_independently() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧬️schema/🧬️mutations/🧩️composite/🎞️animation/🔣️fixture.json")).unwrap();
    let document = serde_json::json!({"asset":{"version":"2.0"},"nodes":fixture["retarget"]["nodes"]});
    let mut snapshot = parse_gltf_document(document.to_string().as_bytes()).unwrap();
    let args_of = |args: &serde_json::Value| semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&args.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
    let config = GltfViewConfig::default();
    let selected = ["node-0".into()];
    let cases = fixture["otherTracks"].as_array().unwrap();
    for (index, case) in cases.iter().enumerate() {
        let tool = case["tool"].as_str().unwrap();
        let planned = plan(tool, &args_of(&case["args"]), &snapshot, &config, &selected, "test").unwrap();
        assert_eq!(planned.select, Some(vec![format!("animation-{index}")]));
        for edit in &planned.mutations {
            assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut snapshot, edit).messages().is_empty());
        }
        let clip = &snapshot.document.animations[index];
        let path = if case["path"] == "rotation" { GltfAnimationPath::Rotation } else { GltfAnimationPath::Scale };
        assert_eq!(clip.channels[0].target.node, Some(0));
        assert_eq!(clip.channels[0].target.path, path);
        let output = decode_accessor(&snapshot.document, &snapshot.buffers, clip.samplers[0].output).unwrap();
        assert_eq!(output.components.iter().map(|value| *value as f32).collect::<Vec<_>>(), serde_json::from_value::<Vec<f32>>(case["values"].clone()).unwrap());
    }
    let glb = encode_glb(&snapshot).unwrap();
    semio_s_artifact_stdio_gltf_test_oracle::standards::v2_0::subsets::any::round_trip(&glb).expect("independent reader accepts both clips");
    let retarget = |value: &serde_json::Value| {
        plan("gltfSetProperty", &args_of(&serde_json::json!({"id":"animation-0","field":"target","row":0,"value":value})), &snapshot, &config, &[], "test")
    };
    assert!(retarget(&fixture["retarget"]["refused"]).is_err());
    for edit in &retarget(&fixture["retarget"]["accepted"]).unwrap().mutations {
        assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut snapshot, edit).messages().is_empty());
    }
    assert_eq!(snapshot.document.animations[0].channels[0].target.node, Some(fixture["retarget"]["accepted"].as_u64().unwrap() as usize));
    let remove = plan("gltfDeleteAnimation", &args_of(&serde_json::json!({"id":"animation-0"})), &snapshot, &config, &["animation-0".into()], "test").unwrap();
    let before = snapshot.clone();
    let mut undo = Vec::new();
    for edit in &remove.mutations {
        undo.push(<GltfMutation as protocol::ColdMutation<GltfSnapshot>>::inverse(edit, &snapshot).unwrap());
        assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut snapshot, edit).messages().is_empty());
    }
    assert_eq!(snapshot.document.animations, vec![before.document.animations[1].clone()]);
    for edit in undo.into_iter().rev().flatten() {
        assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut snapshot, &edit).messages().is_empty());
    }
    assert_eq!(snapshot, before);
}

#[test]
fn appends_a_channel_to_an_existing_clip_from_the_inspector() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧬️schema/🧬️mutations/🧩️composite/🎞️animation/append-fixture.json")).unwrap();
    let args = |value: &serde_json::Value| semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
    let mut snapshot = parse_gltf_document(br#"{"asset":{"version":"2.0"},"nodes":[{"name":"Root"},{"name":"Twins"},{"name":"Twins"}]}"#).unwrap();
    let config = GltfViewConfig::default();
    let add = args(&serde_json::json!({"x":fixture["translation"][0],"y":fixture["translation"][1],"z":fixture["translation"][2],"duration":fixture["duration"]}));
    for edit in plan("gltfAddTranslationAnimation", &add, &snapshot, &config, &["node-0".into()], "test").unwrap().mutations { assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut snapshot, &edit).messages().is_empty()); }
    let prior = snapshot.document.animations[0].samplers[0].clone();
    let append = args(&serde_json::json!({"id":"animation-0","value":"Root","x":fixture["scale"][0],"y":fixture["scale"][1],"z":fixture["scale"][2],"duration":fixture["duration"]}));
    for edit in plan("gltfAppendScaleTrack", &append, &snapshot, &config, &["animation-0".into()], "test").unwrap().mutations { assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut snapshot, &edit).messages().is_empty()); }
    let clip = &snapshot.document.animations[0];
    assert_eq!(clip.samplers[0], prior);
    assert_eq!(clip.channels.len(), 2);
    assert_eq!(clip.channels[1].target.path, GltfAnimationPath::Scale);
    assert_eq!(decode_accessor(&snapshot.document, &snapshot.buffers, clip.samplers[1].output).unwrap().components, vec![1.0,1.0,1.0,2.0,3.0,4.0]);
    assert!(plan("gltfAppendScaleTrack", &append, &snapshot, &config, &[], "test").is_err());
    let numbered = args(&serde_json::json!({"id":"animation-0","value":"0"}));
    assert!(plan("gltfAppendScaleTrack", &numbered, &snapshot, &config, &[], "test").is_err());
    let ambiguous = args(&serde_json::json!({"id":"animation-0","value":"Twins"}));
    assert!(plan("gltfAppendRotationTrack", &ambiguous, &snapshot, &config, &[], "test").is_err());
    let glb = encode_glb(&snapshot).unwrap();
    semio_s_artifact_stdio_gltf_test_oracle::standards::v2_0::subsets::any::round_trip(&glb).expect("independent reader accepts both channels");
}

#[test]
fn creates_and_appends_morph_weight_channels(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🧬️schema/🧬️mutations/🧩️composite/🎞️animation/morph-fixture.json")).unwrap();
    let mut snapshot=parse_gltf_document(br#"{"asset":{"version":"2.0"},"nodes":[{"name":"Face","mesh":0,"weights":[0.25,0.75]},{}],"meshes":[{"weights":[0.5,0.125],"primitives":[{"attributes":{},"targets":[{},{}]}]}]}"#).unwrap();
    let args=|value:&serde_json::Value|semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&value.to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
    let config=GltfViewConfig::default();
    let create=plan("gltfAddWeightsAnimation",&DslValue::Null,&snapshot,&config,&["node-0".into()],"test").unwrap();
    assert_eq!(create.select,Some(vec!["animation-0".into()]));
    for edit in create.mutations{assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut snapshot,&edit).messages().is_empty());}
    let clip=&snapshot.document.animations[0];assert_eq!(clip.channels[0].target.path,GltfAnimationPath::Weights);
    assert_eq!(decode_accessor(&snapshot.document,&snapshot.buffers,clip.samplers[0].output).unwrap().components,serde_json::from_value::<Vec<f64>>(fixture["samples"].clone()).unwrap());
    let edit=args(&serde_json::json!({"id":"animation-0","row":0,"key":1,"component":1,"field":"keyValue","value":0.5}));
    for mutation in plan("gltfSetProperty",&edit,&snapshot,&config,&[],"test").unwrap().mutations{assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut snapshot,&mutation).messages().is_empty());}
    let clip=&snapshot.document.animations[0];assert_eq!(decode_accessor(&snapshot.document,&snapshot.buffers,clip.samplers[0].output).unwrap().components,serde_json::from_value::<Vec<f64>>(fixture["editedSamples"].clone()).unwrap());
    let add=plan("gltfAddTranslationAnimation",&DslValue::Null,&snapshot,&config,&["node-1".into()],"test").unwrap();
    for edit in add.mutations{assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut snapshot,&edit).messages().is_empty());}
    let append=args(&serde_json::json!({"id":"animation-1","value":"Face"}));
    for edit in plan("gltfAppendWeightsTrack",&append,&snapshot,&config,&["animation-1".into()],"test").unwrap().mutations{assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut snapshot,&edit).messages().is_empty());}
    assert_eq!(snapshot.document.animations[1].channels[1].target.path,GltfAnimationPath::Weights);
    assert!(plan("gltfAppendWeightsTrack",&append,&snapshot,&config,&["animation-1".into()],"test").is_err());
    assert!(plan("gltfAddWeightsAnimation",&DslValue::Null,&snapshot,&config,&["node-1".into()],"test").is_err());
}
