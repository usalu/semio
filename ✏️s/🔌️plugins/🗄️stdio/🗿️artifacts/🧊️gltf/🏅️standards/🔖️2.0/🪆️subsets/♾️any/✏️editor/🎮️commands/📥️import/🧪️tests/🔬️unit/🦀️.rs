//! 🧪️ A two-file pick is assembled into one package and joined into the open document.

use super::*;

fn receive(args: &DslValue, snapshot: &GltfSnapshot, instance: u32) -> Result<Plan, Fault> {
    super::receive(args, snapshot, instance, &GltfViewConfig::default(), "fixture")
}
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::parse_gltf_document;

fn file(index: u64, total: u64, name: &str, text: &str) -> DslValue {
    let payload = format!("data:application/octet-stream;base64,{}", semio_framework_io_base64::base64_standard_encode(text.as_bytes()));
    DslValue::object([("mode".to_string(), DslValue::String("add".into())), ("name".to_string(), DslValue::String(name.into())), ("payload".to_string(), DslValue::String(payload)), ("index".to_string(), DslValue::float(index as f64)), ("total".to_string(), DslValue::float(total as f64))])
}

#[test]
fn the_last_file_of_a_pick_imports_the_package_into_the_scene() {
    let base = parse_gltf_document(br#"{"asset":{"version":"2.0"},"scenes":[{"nodes":[]}]}"#).expect("opens");
    let waiting = receive(&file(0, 2, "data.bin", "abcd"), &base, 7).expect("collects");
    assert!(waiting.mutations.is_empty());
    let planned = receive(&file(1, 2, "model.gltf", r#"{"asset":{"version":"2.0"},"scenes":[{"nodes":[0]}],"nodes":[{"name":"Added"}]}"#), &base, 7).expect("imports");
    let mut after = base.clone();
    planned.mutations.iter().for_each(|mutation| assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut after, mutation).messages().is_empty()));
    assert_eq!((after.document.nodes.len(), after.document.scenes[0].nodes.clone()), (1, vec![0]));
}

#[test]
fn a_pick_belongs_to_its_instance_and_a_cancel_forgets_it() {
    let base = parse_gltf_document(br#"{"asset":{"version":"2.0"}}"#).expect("opens");
    let last = file(1, 2, "model.gltf", r#"{"asset":{"version":"2.0"}}"#);
    receive(&file(0, 2, "data.bin", "abcd"), &base, 1).expect("collects");
    assert!(receive(&last, &base, 2).is_err());
    discard(1);
    assert!(receive(&last, &base, 1).is_err());
}

#[test]
fn a_pick_rejects_inconsistent_counts_and_malformed_data_urls() {
    let base = parse_gltf_document(br#"{"asset":{"version":"2.0"}}"#).expect("opens");
    assert!(receive(&file(0, 0, "model.gltf", "{}"), &base, 31).is_err());
    receive(&file(0, 3, "a.bin", "a"), &base, 32).expect("collects");
    assert!(receive(&file(1, 2, "model.gltf", r#"{"asset":{"version":"2.0"}}"#), &base, 32).is_err());
    let invalid = DslValue::object([("payload".to_string(), DslValue::String("data:broken".into()))]);
    assert!(receive(&invalid, &base, 33).is_err());
}

#[test]
fn a_pick_refuses_a_payload_beyond_its_remaining_byte_budget() {
    let cases: serde_json::Value = serde_json::from_slice(include_bytes!("../../../../🧪️tests/🧫️fixtures/📂️natural/pick-budget.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let payload = case["payload"].as_str().unwrap();
        let remaining = case["remaining"].as_u64().unwrap() as usize;
        let expected: Option<Vec<u8>> = serde_json::from_value(case["decoded"].clone()).unwrap();
        assert_eq!(bytes_of("model.gltf", payload, remaining).ok(), expected, "{case}");
    }
}

#[test]
fn export_refuses_missing_resources_and_embeds_resolved_buffers() {
    let missing_buffer = parse_gltf_document(br#"{"asset":{"version":"2.0"},"buffers":[{"byteLength":4,"uri":"mesh.bin"}]}"#).expect("opens");
    let missing_image = parse_gltf_document(br#"{"asset":{"version":"2.0"},"images":[{"uri":"texture.png"}]}"#).expect("opens");
    assert!(super::super::export(&missing_buffer, &DslValue::Null).is_err());
    assert!(super::super::export(&missing_image, &DslValue::Null).is_err());
    let mut resolved = missing_buffer;
    resolved.buffers[0] = b"abcd".to_vec();
    assert!(super::super::export(&resolved, &DslValue::Null).is_ok());
}

#[test]
fn packaged_resources_survive_gltf_export() {
    let source = include_bytes!("../../../../🧪️tests/🧫️fixtures/📂️natural/io-workflow.gltf");
    let files = vec![("model.gltf".into(), source.to_vec()), ("mesh.bin".into(), b"abcd".to_vec()), ("texture.png".into(), b"image bytes".to_vec())];
    let snapshot = scene_assembly::import_package(files).expect("package opens");
    let args = DslValue::object([("format".to_string(), DslValue::String("gltf".into()))]);
    let Effect::DownloadMediaExport { data, .. } = super::super::export(&snapshot, &args).expect("exports") else { panic!("expected download") };
    let bytes = semio_framework_io_base64::base64_standard_decode(&data).expect("base64");
    let json: serde_json::Value = serde_json::from_slice(&bytes).expect("independent JSON reader");
    assert_eq!(json["buffers"][0]["uri"], "data:application/octet-stream;base64,YWJjZA==");
    assert!(json["images"][0]["uri"].as_str().unwrap().ends_with("aW1hZ2UgYnl0ZXM="));
    let Effect::DownloadMediaExport { data, .. } = super::super::export(&snapshot, &DslValue::Null).expect("exports GLB") else { panic!("expected download") };
    let glb = semio_framework_io_base64::base64_standard_decode(&data).expect("base64");
    assert_eq!(&glb[..4], b"glTF");
    let json_length = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
    let json: serde_json::Value = serde_json::from_slice(&glb[20..20 + json_length]).expect("independent JSON reader");
    assert_eq!(json["buffers"][0]["byteLength"], 4);
    assert_eq!(&glb[20 + json_length + 8..], b"abcd");
}

#[test]
fn replacing_a_document_advances_the_fit_epoch_and_preserves_other_masks() {
    let fixture: serde_json::Value = serde_json::from_slice(include_bytes!("../../../../🧪️tests/🔬️unit/🧫️snapshot-view.json")).unwrap();
    let document = fixture["document"].as_str().unwrap();
    let other = fixture["other"].as_str().unwrap();
    let count = fixture["count"].as_u64().unwrap() as usize;
    let hidden: Vec<u32> = serde_json::from_value(fixture["hidden"].clone()).unwrap();
    let folded: Vec<u32> = serde_json::from_value(fixture["folded"].clone()).unwrap();
    let mark = |entries: &[String], document: &str, indices: &[u32]| crate::viewer::gltf::surface::lineage::Lineage::of(&GltfViewConfig::default(), document, count).marked(&GltfViewConfig::default(), entries, document, indices);
    let other_hidden = mark(&[], other, &hidden);
    let other_folded = mark(&[], other, &folded);
    let config = GltfViewConfig {
        hidden: mark(&other_hidden, document, &hidden),
        collapsed: mark(&other_folded, document, &folded),
        frame_epoch: 7.0,
        ..Default::default()
    };
    let base = GltfSnapshot::default();
    let DslValue::Object(mut args) = file(0, 1, "model.gltf", r#"{"asset":{"version":"2.0"}}"#) else { panic!("file") };
    args.iter_mut().find(|(key, _)| key == "mode").expect("mode").1 = DslValue::String("open".into());
    let planned = super::receive(&DslValue::Object(args), &base, 971, &config, document).expect("opens");
    let expected = &fixture["afterReplace"];
    assert!(planned.config.contains(&GltfViewConfigMutation::Hidden(serde_json::from_value(expected["hidden"].clone()).unwrap())));
    assert!(planned.config.contains(&GltfViewConfigMutation::Collapsed(serde_json::from_value(expected["folded"].clone()).unwrap())));
    assert!(planned.config.contains(&GltfViewConfigMutation::FrameEpoch(expected["frameEpoch"].as_f64().unwrap())));
}

#[test]
fn scoped_picks_ignore_old_callbacks_and_old_abort() {
    fn tagged(index: u64, total: u64, sequence: &str) -> DslValue {
        let DslValue::Object(mut fields) = file(index, total, "data.bin", "data") else { unreachable!() };
        fields.push(("pickSequence".into(), DslValue::String(sequence.into())));
        DslValue::Object(fields)
    }
    assert!(begin_pick(120, "1"));
    assert!(collect(&tagged(0, 2, "1"), 120).unwrap().is_none());
    assert!(begin_pick(120, "2"));
    assert!(collect(&tagged(0, 2, "2"), 120).unwrap().is_none());
    assert!(collect(&tagged(1, 2, "1"), 120).is_err());
    assert!(!retire_pick(120, "1", "abort"));
    assert_eq!(collect(&tagged(1, 2, "2"), 120).unwrap().unwrap().len(), 2);
    assert!(retire_pick(120, "2", "finish"));
    assert!(collect(&tagged(0, 1, "2"), 120).is_err());
    assert!(!begin_pick(120, "1"));
}

#[test]
fn scoped_pick_follows_the_explicit_terminal_fixture() {
    let steps: serde_json::Value = serde_json::from_slice(include_bytes!("../../../../🧪️tests/🧫️fixtures/📂️natural/pick-protocol.json")).unwrap();
    for step in steps.as_array().unwrap() {
        let kind = step["kind"].as_str().unwrap();
        let sequence = step["sequence"].as_str().unwrap();
        let accepted = match kind {
            "begin" => begin_pick(121, sequence),
            "finish" | "abort" => retire_pick(121, sequence, kind),
            "file" => {
                let DslValue::Object(mut fields) = file(step["index"].as_u64().unwrap(), step["total"].as_u64().unwrap(), "data.bin", "data") else { unreachable!() };
                fields.push(("pickSequence".into(), DslValue::String(sequence.into())));
                collect(&DslValue::Object(fields), 121).is_ok()
            }
            _ => panic!("unknown fixture step"),
        };
        assert_eq!(accepted, step["accepted"].as_bool().unwrap(), "{step}");
    }
}

#[test]
fn a_file_that_cannot_be_opened_is_refused_by_name_with_the_reason_in_both_languages() {
    let base = parse_gltf_document(br#"{"asset":{"version":"2.0"}}"#).expect("opens");
    let Err(fault) = receive(&file(0, 1, "broken.gltf", "{"), &base, 4711) else { panic!("refused") };
    assert_eq!(fault.code.as_str(), "gltf.finding.invalid-document");
    assert_eq!(fault.param("file"), Some("broken.gltf"));
    let (english, german) = (fault.param("reason").expect("reason"), fault.param("reason.de").expect("Grund"));
    assert_ne!(english, german);
    assert!(fault.message.starts_with("broken.gltf cannot be opened. ") && fault.message.contains(english), "{}", fault.message);
    let Err(fault) = receive(&file(0, 1, "notes.bin", "abcd"), &base, 4712) else { panic!("refused") };
    assert_eq!((fault.code.as_str(), fault.param("file")), ("gltf.package.without-document", Some("notes.bin")));
}

#[test]
fn an_opened_file_carries_the_bounds_its_view_frames() {
    let off_centre = r#"{"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],"nodes":[{"mesh":0,"translation":[40,0,0]}],"meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],"accessors":[{"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}]}"#;
    let DslValue::Object(mut args) = file(0, 1, "model.gltf", off_centre) else { panic!("file") };
    args.iter_mut().find(|(key, _)| key == "mode").expect("mode").1 = DslValue::String("open".into());
    let config = GltfViewConfig { frame_epoch: 2.0, ..Default::default() };
    let planned = super::receive(&DslValue::Object(args), &GltfSnapshot::default(), 972, &config, "fixture").expect("opens");
    assert!(planned.config.contains(&GltfViewConfigMutation::Frame(vec![3.0, 40.0, 0.0, 0.0, 41.0, 1.0, 0.0])), "{:?}", planned.config);
}
