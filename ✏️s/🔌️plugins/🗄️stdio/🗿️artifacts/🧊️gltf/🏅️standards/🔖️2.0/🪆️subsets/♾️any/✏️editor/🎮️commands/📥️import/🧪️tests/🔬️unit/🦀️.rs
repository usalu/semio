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
fn malformed_counts_are_refused_without_replacing_a_pending_pick() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("pick-counts.json")).unwrap();
    let base = parse_gltf_document(br#"{"asset":{"version":"2.0"},"scenes":[{"nodes":[]}]}"#).unwrap();
    for (i, invalid) in fixture["invalid"].as_array().unwrap().iter().enumerate() {
        let instance = 2000 + i as u32;
        receive(&file(0, 2, "data.bin", "abcd"), &base, instance).unwrap();
        for field in ["index", "total"] {
            let mut args = serde_json::json!({"mode":"add","name":"other.bin","payload":"wrong","index":0,"total":2});
            args[field] = invalid.clone();
            let args = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&args.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
            assert!(super::receive_controlled(&args, &base, instance, &GltfViewConfig::default(), "fixture", &mut || true).is_err(), "{field}: {invalid}");
        }
        let planned = receive(&file(1, 2, "model.gltf", fixture["document"].as_str().unwrap()), &base, instance).expect("original pick survives");
        let mut after = base.clone();
        for mutation in &planned.mutations { assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut after, mutation).messages().is_empty()); }
        assert_eq!(after.document.nodes[0].name.as_deref(), Some("kept"));
        assert_eq!(after.buffers[0], b"abcd");
        let glb = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::export::encode_glb(&after).unwrap();
        let oracle = semio_s_artifact_stdio_gltf_test_oracle::standards::v2_0::subsets::any::round_trip(&glb).unwrap();
        let reopened = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::decode_glb(&oracle).unwrap();
        assert_eq!(reopened.buffers[0], b"abcd");
    }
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
fn export_accepts_required_meshopt_placeholder_but_refuses_missing_real_buffers() {
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::decode_glb;
    let source = include_bytes!("../../../../../🚪️io/📤️export/🧪️tests/🔬️unit/meshopt-unlit.json");
    let snapshot = scene_assembly::import_package(vec![("model.gltf".into(), source.to_vec())]).unwrap();
    for (format, glb) in [("gltf", false), ("glb", true)] {
        let args = DslValue::object([("format".to_string(), DslValue::String(format.into()))]);
        let Effect::DownloadMediaExport { data, .. } = super::super::export(&snapshot, &args).expect("export") else { panic!("expected download") };
        let bytes = semio_framework_io_base64::base64_standard_decode(&data).unwrap();
        let exported = if glb { decode_glb(&bytes) } else { parse_gltf_document(&bytes) }.unwrap();
        let fallback = usize::from(glb);
        assert_eq!(exported.document.buffers[fallback].byte_length, 36);
        assert!(exported.document.buffers[fallback].uri.is_none());
        assert_eq!(exported.document.materials, snapshot.document.materials);
        assert_eq!(exported.buffers[1 - fallback], snapshot.buffers[1]);
    }
    let mut missing = snapshot.clone();
    missing.buffers[1].clear();
    assert!(super::super::export(&missing, &DslValue::Null).is_err());
    let mut optional = snapshot.clone();
    optional.document.extensions_required.clear();
    assert!(super::super::export(&optional, &DslValue::Null).is_err());
    let mut absent_owner = snapshot;
    absent_owner.buffers.clear();
    assert!(super::super::export(&absent_owner, &DslValue::Null).is_err());
}

#[test]
fn required_meshopt_placeholder_opens_and_adds_but_missing_resources_refuse() {
    let text = include_str!("../../../../../🚪️io/📤️export/🧪️tests/🔬️unit/meshopt-unlit.json");
    let base = parse_gltf_document(br#"{"asset":{"version":"2.0"},"scenes":[{"nodes":[]}]}"#).unwrap();
    let request = |mode: &str, content: &str| {
        let DslValue::Object(mut fields) = file(0, 1, "model.gltf", content) else { unreachable!() };
        fields.iter_mut().find(|(key, _)| key == "mode").unwrap().1 = DslValue::String(mode.into());
        DslValue::Object(fields)
    };
    let opened = receive(&request("open", text), &base, 701).expect("required placeholder opens");
    assert!(matches!(opened.effects.as_slice(), [Effect::LoadDocument { .. }]));
    let added = receive(&request("add", text), &base, 702).expect("required placeholder adds");
    assert!(!added.mutations.is_empty());
    let mut after = base.clone();
    for mutation in &added.mutations { assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut after, mutation).messages().is_empty()); }
    let assembly = scene_assembly::assemble(&after, None);
    assert_eq!(assembly.meshes.len(), 1);
    let body: serde_json::Value = serde_json::from_str(&scene_assembly::mesh_body_json(&after, 0, 0).unwrap()).unwrap();
    let positions = semio_framework_io_base64::base64_standard_decode(body["positions"]["f32"].as_str().unwrap()).unwrap();
    let expected: Vec<u8> = [0f32, 0., 0., 1., 0., 0., 0., 1., 0.].into_iter().flat_map(f32::to_le_bytes).collect();
    assert_eq!(positions, expected);
    let mut optional: serde_json::Value = serde_json::from_str(text).unwrap();
    optional["extensionsRequired"] = serde_json::json!([]);
    assert!(receive(&request("open", &optional.to_string()), &base, 703).is_err());
    assert!(receive(&request("add", &optional.to_string()), &base, 704).is_err());
    let required = parse_gltf_document(text.as_bytes()).unwrap();
    assert!(!scene_assembly::assemble(&required, None).findings.iter().any(|finding| finding.code == "buffer-too-short"));
    let optional_snapshot = parse_gltf_document(optional.to_string().as_bytes()).unwrap();
    assert!(scene_assembly::assemble(&optional_snapshot, None).findings.iter().any(|finding| finding.code == "buffer-too-short"));
    let mut missing: serde_json::Value = serde_json::from_str(text).unwrap();
    missing["buffers"][1]["uri"] = "missing.bin".into();
    assert!(receive(&request("open", &missing.to_string()), &base, 705).is_err());
    assert!(receive(&request("add", &missing.to_string()), &base, 706).is_err());
    missing["buffers"][1]["uri"] = "data:application/octet-stream;base64,AQID".into();
    assert!(receive(&request("open", &missing.to_string()), &base, 707).is_err());
    assert!(receive(&request("add", &missing.to_string()), &base, 708).is_err());
}

#[test]
fn ktx2_sidecars_are_selectable_for_document_import() {
    for mode in ["open", "add", "image"] {
        let args = DslValue::object([("mode".into(), DslValue::String(mode.into()))]);
        let Effect::RequestFileOpen { accept, multiple, .. } = request(&args, None) else {
            panic!("expected a file request for {mode}");
        };
        let document = mode != "image";
        assert_eq!(multiple, document);
        assert_eq!(accept.split(',').any(|entry| entry == ".ktx2"), document);
    }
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
        playback_epoch: fixture["beforePlaybackEpoch"].as_u64().unwrap() as u32,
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
    assert!(planned.config.contains(&GltfViewConfigMutation::PlaybackEpoch(expected["playbackEpoch"].as_u64().unwrap() as u32)));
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
    assert!(planned.config.contains(&GltfViewConfigMutation::Frame(vec![3.0, 40.0, 0.0, 0.0, 41.0, 0.0, 1.0])), "{:?}", planned.config);
}

#[test]
fn picture_picker_refuses_a_document_that_changed_before_the_file_arrived() {
    fn owner(document: &str, byte: u8) -> AppOperationContext {
        AppOperationContext {
            app_instance_id: 7, parent_document_id: document.into(), operation_id: 2, generation: 1,
            canonical_base_revision: [byte; 32], retained: Default::default(), authoring_seed: String::new(),
        }
    }

    let fixture: serde_json::Value = serde_json::from_str(include_str!("image-picker-target.json")).unwrap();
    let captured = &fixture["captured"];
    let picker_owner = owner(captured["document"].as_str().unwrap(), captured["byte"].as_u64().unwrap() as u8);
    let picker = DslValue::object([("mode".into(), DslValue::String("image".into())), ("id".into(), DslValue::String("image-0".into()))]);
    let Effect::RequestFileOpen { args: Some(ticket), .. } = request(&picker, Some(&picker_owner)) else { panic!("picture picker arguments") };
    let document = ticket.get("imageDocument").unwrap().clone();
    let revision = ticket.get("imageRevision").unwrap().clone();

    for row in fixture["cases"].as_array().unwrap() {
        let case_owner = row["document"].as_str().map(|document| owner(document, row["byte"].as_u64().unwrap() as u8));
        let mut fields = vec![("mode".into(), DslValue::String(row["mode"].as_str().unwrap().into()))];
        match row["details"].as_str().unwrap() {
            "both" => fields.extend([("imageDocument".into(), document.clone()), ("imageRevision".into(), revision.clone())]),
            "document" => fields.push(("imageDocument".into(), document.clone())),
            "none" => (),
            _ => panic!("unknown fixture"),
        }
        let allowed = verify_picture_owner(&DslValue::object(fields), case_owner.as_ref()).is_ok();
        assert_eq!(allowed, row["allowed"].as_bool().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn decode_cancellation_stops_before_unscoped_pick_is_staged(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("cancellation.json")).unwrap();
 for (i,case) in fixture["cases"].as_array().unwrap().iter().enumerate(){let length=case["bytes"].as_u64().unwrap() as usize;let raw=vec![b'a';length];let payload=if case["kind"]=="base64"{format!("data:application/octet-stream;base64,{}",base64_standard_encode(&raw))}else{String::from_utf8(raw.clone()).unwrap()};let cancel_at=case["cancelAt"].as_u64().unwrap() as usize;let mut calls=0usize;let mut continue_work=||{calls+=1;cancel_at==0||calls<cancel_at};let result=bytes_of_controlled("input.bin",&payload,MAXIMUM_PICK_BYTES,&mut continue_work);if cancel_at==0{assert_eq!(result.unwrap(),raw)}else{assert!(result.is_err());assert_eq!(calls,cancel_at)}
  let instance=8100+i as u32;let args=file(0,2,"input.bin",&payload);let mut calls=0;let mut continue_work=||{calls+=1;calls<2};assert!(collect_controlled(&args,instance,&mut continue_work).is_err());assert!(received().get(&instance).is_none());
 }
}

#[test]
fn cancellation_interrupts_long_data_uri_header_and_preserves_prior_file(){
 let header=format!("data:{};base64,YQ==","x".repeat(9000));let mut calls=0;let mut keep=||{calls+=1;calls<2};assert!(bytes_of_controlled("input.bin",&header,MAXIMUM_PICK_BYTES,&mut keep).is_err());assert_eq!(calls,2);
 let instance=8294;assert!(collect(&file(0,2,"first.bin","first"),instance).unwrap().is_none());let mut calls=0;let mut keep=||{calls+=1;calls<2};assert!(collect_controlled(&file(1,2,"second.bin",&"a".repeat(10000)),instance,&mut keep).is_err());let files=collect(&file(1,2,"second.bin","second"),instance).unwrap().unwrap();assert_eq!(files[0].1,b"first");assert_eq!(files[1].1,b"second");
}

#[test]
fn live_original_job_token_interrupts_decode() {
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;
    let mut caller = OriginalWorkFixture::new();
    let stock = OriginalWorkFixture::stock();
    let token = caller.cancel().clone();
    let payload = format!("data:application/octet-stream;base64,{}", base64_standard_encode(&vec![97; 10000]));
    let mut observed = false;
    let result = caller.work_turn(stock, 100000, |cx| {
        let mut calls = 0;
        let mut keep_going = || { calls += 1; if calls == 4 { token.cancel_now(); } !cx.is_cancelled() };
        assert!(bytes_of_controlled("input.bin", &payload, MAXIMUM_PICK_BYTES, &mut keep_going).is_err());
        observed = cx.is_cancelled();
        Ok(())
    });
    if let Err(error) = result { caller.retire_owned(error, stock); }
    assert!(observed);
    drop(token);
    caller.finish();
}
