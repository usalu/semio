//! 🧪️ The retained command hook receives the original input under work custody.
use super::*;
use semio_framework_value::DslValue;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
#[test]
fn receives_the_actual_original_file_command(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🧪️tests/fixture.json")).unwrap();let payload=fixture["cases"][0]["payload"].as_str().unwrap().to_owned();let pointer=payload.as_ptr();let mut command=GltfAnyEditCommand::Run{tool:"gltfImportFiles".into(),args:DslValue::object([("payload".into(),DslValue::String(payload))])};let mut work=FileWork::default();let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();caller.work_turn(grant,0,|cx|{assert!(!work.receive_original_command(&mut command,cx)?);Ok(())}).unwrap();let GltfAnyEditCommand::Run{args,..}=&command else{panic!()};assert_eq!(args.get("payload").unwrap().as_str().unwrap().as_ptr(),pointer);
 for _ in 0..1000{if work.transaction.received(){break}caller.work_turn(grant,4096,|cx|{work.receive_original_command(&mut command,cx)?;Ok(())}).unwrap()}assert!(work.transaction.received());for _ in 0..10000{if work.terminal_is_empty(){break}caller.turn(grant,|cx|{work.close_step(cx)?;Ok(())}).unwrap()}assert!(work.terminal_is_empty());caller.retire_owned(command,grant);caller.finish();
}

#[test]
fn command_adapter_preserves_original_arguments_and_refusal(){
 let mut command=GltfAnyEditCommand::Run{tool:"gltfImportFiles".into(),args:DslValue::object([("payload".into(),DslValue::String("data:;base64,AQID".into()))])};
 let before=match &command{GltfAnyEditCommand::Run{args,..}=>args as *const DslValue,_=>unreachable!()};assert_eq!(file_arguments(&command).unwrap() as *const DslValue,before);assert_eq!(file_arguments_mut(&mut command).unwrap() as *mut DslValue as *const DslValue,before);
 let mut wrong=GltfAnyEditCommand::Run{tool:"anotherTool".into(),args:DslValue::object([("payload".into(),DslValue::String("keep".into()))])};let error=file_arguments(&wrong).unwrap_err();assert_eq!(error.kind,ValueRefusalKind::InvalidValue);assert_eq!(error.message,"a file command is required");let error=file_arguments_mut(&mut wrong).unwrap_err();assert_eq!(error.kind,ValueRefusalKind::InvalidValue);assert_eq!(error.message,"a file command is required");let GltfAnyEditCommand::Run{args,..}=&wrong else{unreachable!()};assert_eq!(args.get("payload").unwrap().as_str(),Some("keep"));
 let mut example=GltfAnyEditCommand::SetActiveExample{example_id:"x".into()};assert!(file_arguments(&example).is_err());assert!(file_arguments_mut(&mut example).is_err());
}

fn stage_package(work: &mut FileWork, owner: &ArtifactInstanceOperationOwnerHandle, command: &mut GltfAnyEditCommand, caller: &mut OriginalWorkFixture) {
    assert_eq!(stage_file(work, owner, command, caller), FileOutcome::ReadyForAssembly);
}

fn stage_file(work: &mut FileWork, owner: &ArtifactInstanceOperationOwnerHandle, command: &mut GltfAnyEditCommand, caller: &mut OriginalWorkFixture) -> FileOutcome {
    let grant = OriginalWorkFixture::stock();
    for _ in 0..10_000 {
        if work.transaction.received() { break; }
        caller.work_turn(grant, 4096, |cx| { work.receive_original_command(command, cx)?; Ok(()) }).unwrap();
    }
    assert!(work.transaction.received());
    for _ in 0..100_000 {
        let outcome = caller.work_turn(grant, 4096, |cx| work.transaction.step(owner, file_arguments(command)?, cx)).unwrap();
        if outcome != FileOutcome::Pending { return outcome; }
    }
    panic!("staged file did not settle");
}

#[test]
fn staged_direct_files_reach_typed_document_and_close_before_source(){
 use semio_plugin::{ArtifactInstanceOperationOwnerAliasRetirement,plugin_app_close_prelude::EmptyArtifactInstanceOperationOwner};use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfDocument;
 let fixture:serde_json::Value=serde_json::from_str(include_str!("assembly.json")).unwrap();let oracle:GltfDocument=semio_framework_pack_json::from_json_str("{\"asset\":{\"version\":\"2.0\"}}",semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
 for case in fixture["cases"].as_array().unwrap(){let owner=ArtifactInstanceOperationOwnerHandle::new(Box::new(EmptyArtifactInstanceOperationOwner));let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();let mut command=GltfAnyEditCommand::Run{tool:"gltfImportFiles".into(),args:DslValue::object([("name".into(),DslValue::String(case["name"].as_str().unwrap().into())),("payload".into(),DslValue::String(case["payload"].as_str().unwrap().into()))])};let mut work=FileWork::default();stage_package(&mut work,&owner,&mut command,&mut caller);
  let original=work.transaction.files_mut().unwrap().as_ref().unwrap()[0].1.as_ptr();let capacity=work.transaction.files_mut().unwrap().as_ref().unwrap()[0].1.capacity();for _ in 0..100000{if !work.receiver.wire_released(){assert!(!work.direct.ready())}if work.direct.ready(){break}caller.work_turn(grant,4096,|cx|{work.prepare_package(cx)?;Ok(())}).unwrap()}assert!(work.receiver.wire_released());assert_eq!(work.document(),Some(&oracle));caller.work_turn(grant,4096,|cx|{let file=work.direct_file_mut(cx).unwrap().as_ref().unwrap();assert_eq!(file.1.as_ptr(),original);assert_eq!(file.1.capacity(),capacity);Ok(())}).unwrap();assert_eq!(work.wire_kind().unwrap(),if case["kind"]=="glb"{super::super::wire_source::WireKind::Glb}else{super::super::wire_source::WireKind::Json});if let Some(range)=work.bin_range(){assert_eq!((range.start,range.end),(case["bin"][0].as_u64().unwrap() as usize,case["bin"][1].as_u64().unwrap() as usize))}else{assert!(case["bin"].is_null())}
  for _ in 0..100000{if work.terminal_is_empty(){break}if !work.receiver.terminal_is_empty(){assert!(!work.source.empty())}caller.turn(grant,|cx|{work.close_step(cx)?;Ok(())}).unwrap()}assert!(work.terminal_is_empty());caller.retire_owned(command,grant);let mut alias=ArtifactInstanceOperationOwnerAliasRetirement::new(owner);for _ in 0..100000{if alias.terminal_is_empty(){break}caller.turn(grant,|cx|{alias.step(cx,grant).map_err(OriginalTurnFailure::from)?;Ok(())}).unwrap()}assert!(alias.terminal_is_empty());caller.finish();}
}

#[test]
fn cancellation_prefixes_retire_decoder_before_original_package(){
 use semio_plugin::{ArtifactInstanceOperationOwnerAliasRetirement,plugin_app_close_prelude::EmptyArtifactInstanceOperationOwner};
 let fixture:serde_json::Value=serde_json::from_str(include_str!("assembly.json")).unwrap();for cut in fixture["cancelAfterTurns"].as_array().unwrap(){let owner=ArtifactInstanceOperationOwnerHandle::new(Box::new(EmptyArtifactInstanceOperationOwner));let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();let mut command=GltfAnyEditCommand::Run{tool:"gltfImportFiles".into(),args:DslValue::object([("name".into(),DslValue::String("scene.gltf".into())),("payload".into(),DslValue::String(fixture["cases"][0]["payload"].as_str().unwrap().into()))])};let mut work=FileWork::default();stage_package(&mut work,&owner,&mut command,&mut caller);for _ in 0..cut.as_u64().unwrap(){caller.work_turn(grant,4096,|cx|{work.prepare_package(cx)?;Ok(())}).unwrap()}caller.cancel().cancel_now();
  for _ in 0..100000{if work.terminal_is_empty(){break}caller.turn(grant,|cx|{work.close_step(cx)?;Ok(())}).unwrap()}assert!(work.terminal_is_empty());caller.retire_owned(command,grant);let mut alias=ArtifactInstanceOperationOwnerAliasRetirement::new(owner);for _ in 0..100000{if alias.terminal_is_empty(){break}caller.turn(grant,|cx|{alias.step(cx,grant).map_err(OriginalTurnFailure::from)?;Ok(())}).unwrap()}assert!(alias.terminal_is_empty());caller.finish();}
}

#[test]
fn direct_glb_refuses_invalid_bin_before_taking_original_bytes() {
    use semio_plugin::{ArtifactInstanceOperationOwnerAliasRetirement, plugin_app_close_prelude::EmptyArtifactInstanceOperationOwner};
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::read_glb_document;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("direct-glb-refusal.json")).unwrap();
    let grant = OriginalWorkFixture::stock();
    for case in fixture.as_array().unwrap() {
        let owner = ArtifactInstanceOperationOwnerHandle::new(Box::new(EmptyArtifactInstanceOperationOwner));
        let mut caller = OriginalWorkFixture::new();
        let mut command = GltfAnyEditCommand::Run {
            tool: "gltfImportFiles".into(),
            args: DslValue::object([
                ("name".into(), DslValue::String(case["name"].as_str().unwrap().into())),
                ("payload".into(), DslValue::String(case["payload"].as_str().unwrap().into())),
            ]),
        };
        let mut work = FileWork::default();
        stage_package(&mut work, &owner, &mut command, &mut caller);
        let source = &work.transaction.files_mut().unwrap().as_ref().unwrap()[0].1;
        let message = read_glb_document(source).err().expect("the shipped GLB parser accepted invalid BIN");
        assert!(message.contains(case["message"].as_str().unwrap()));
        let mut refused = false;
        for _ in 0..100_000 {
            refused = caller.work_turn(grant, 4096, |cx| Ok(work.prepare_package(cx).is_err())).unwrap();
            if refused { break; }
        }
        assert!(refused);
        assert!(work.document().is_some(), "JSON should settle before BIN validation");
        assert!(!work.direct.ready());
        assert!(!work.receiver.wire_released());
        assert!(work.assembled_snapshot().is_none());
        for _ in 0..100_000 {
            if work.terminal_is_empty() { break; }
            caller.turn(grant, |cx| { work.close_step(cx)?; Ok(()) }).unwrap();
        }
        assert!(work.terminal_is_empty());
        caller.retire_owned(command, grant);
        let mut alias = ArtifactInstanceOperationOwnerAliasRetirement::new(owner);
        for _ in 0..100_000 {
            if alias.terminal_is_empty() { break; }
            caller.turn(grant, |cx| { alias.step(cx, grant).map_err(OriginalTurnFailure::from)?; Ok(()) }).unwrap();
        }
        assert!(alias.terminal_is_empty());
        caller.finish();
    }
}

#[test]
fn direct_glb_reuses_original_storage_only_when_package_resolution_is_unneeded() {
    use semio_plugin::{ArtifactInstanceOperationOwnerAliasRetirement,plugin_app_close_prelude::EmptyArtifactInstanceOperationOwner};

    let fixture: serde_json::Value = serde_json::from_str(include_str!("direct-bin.json")).unwrap();
    for case in fixture.as_array().unwrap() {
        let owner = ArtifactInstanceOperationOwnerHandle::new(Box::new(EmptyArtifactInstanceOperationOwner));
        let mut caller = OriginalWorkFixture::new();
        let grant = OriginalWorkFixture::stock();
        let mut command = GltfAnyEditCommand::Run {
            tool: "gltfImportFiles".into(),
            args: DslValue::object([
                ("name".into(), DslValue::String(case["name"].as_str().unwrap().into())),
                ("payload".into(), DslValue::String(case["payload"].as_str().unwrap().into())),
            ]),
        };
        let mut work = FileWork::default();
        stage_package(&mut work, &owner, &mut command, &mut caller);
        let source = &work.transaction.files_mut().unwrap().as_ref().unwrap()[0].1;
        let pointer = source.as_ptr();
        let capacity = source.capacity();
        for at in 0..100_000 {
            if work.direct_resources.result().is_some() {
                break;
            }
            caller.work_turn(grant, 4096, |cx| {
                work.prepare_package(cx)?;
                Ok(())
            }).unwrap();
            assert!(at < 99_999, "direct resource scan did not finish");
        }
        let expected = if case["result"] == "bin" { DirectResourceOutcome::Bin } else { DirectResourceOutcome::Package };
        assert_eq!(work.direct_resources.result(), Some(expected));
        caller.work_turn(grant, 4096, |cx| {
            if expected == DirectResourceOutcome::Bin {
                let bytes = &work.direct_file_mut(cx).unwrap().as_ref().unwrap().1;
                assert_eq!(bytes.as_ptr(), pointer); assert_eq!(bytes.capacity(), capacity);
                let bin: Vec<u8> = case["bin"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
                assert_eq!(bytes, &bin);
            } else {
                assert!(!work.direct.ready());
                let bytes = &work.files(cx)?.unwrap()[0].1;
                assert_eq!(bytes.as_ptr(), pointer); assert_eq!(bytes.capacity(), capacity);
                assert_eq!(bytes.len(), case["rawBytes"].as_u64().unwrap() as usize);
                assert!(bytes.starts_with(b"glTF"));
            }
            Ok(())
        }).unwrap();
        if expected == DirectResourceOutcome::Bin {
            for at in 0..100_000 {
                if work.resolved_buffers().is_some() {
                    break;
                }
                caller.work_turn(grant, 4096, |cx| {
                    work.prepare_package(cx)?;
                    Ok(())
                }).unwrap();
                assert!(at < 99_999, "direct BIN did not reach its buffer row");
            }
            let buffers = work.resolved_buffers().unwrap();
            assert_eq!(buffers.len(), 1);
            assert_eq!(buffers[0].as_ptr(), pointer);
            assert_eq!(buffers[0].capacity(), capacity);
            assert_eq!(buffers[0], [19, 53, 127]);
            for at in 0..100_000 {
                if work.assembled_snapshot().is_some() {
                    break;
                }
                caller.work_turn(grant, 4096, |cx| {
                    work.prepare_package(cx)?;
                    Ok(())
                }).unwrap();
                assert!(at < 99_999, "direct BIN snapshot did not settle");
            }
            let candidate = work.assembled_snapshot().unwrap();
            assert_eq!(candidate.document.asset.version, "2.0");
            assert_eq!(candidate.document.buffers[0].byte_length, 3);
            assert_eq!(candidate.source_form, GltfSourceForm::Glb);
            let opaque = case["omittedOpaqueGlbChunks"].as_bool().unwrap_or_default();
            assert_eq!(candidate.omitted_opaque_glb_chunks, opaque);
            let (_, encoded) = case["payload"].as_str().unwrap().split_once(',').unwrap();
            let bytes = semio_framework_io_base64::base64_standard_decode(encoded).unwrap();
            let decoded = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::decode_glb(&bytes).unwrap();
            assert_eq!(decoded.omitted_opaque_glb_chunks, opaque);
            assert_eq!(decoded.document, candidate.document);
            assert_eq!(decoded.buffers, candidate.buffers);
            assert_eq!(candidate.buffers[0].as_ptr(), pointer);
            assert_eq!(candidate.buffers[0].capacity(), capacity);
            assert_eq!(candidate.buffers[0], [19, 53, 127]);
            assert!(work.document().is_none());
            assert!(work.resolved_buffers().is_none());
        }
        for at in 0..100_000 {
            if work.terminal_is_empty() {
                break;
            }
            caller.turn(grant, |cx| {
                work.close_step(cx)?;
                Ok(())
            }).unwrap();
            assert!(at < 99_999, "direct resource custody did not retire");
        }
        caller.retire_owned(command, grant);
        let mut alias = ArtifactInstanceOperationOwnerAliasRetirement::new(owner);
        for at in 0..100_000 {
            if alias.terminal_is_empty() {
                break;
            }
            caller.turn(grant, |cx| {
                alias.step(cx, grant).map_err(OriginalTurnFailure::from)?;
                Ok(())
            }).unwrap();
            assert!(at < 99_999, "mounted ownership did not retire");
        }
        caller.finish();
    }
}

#[test]
fn direct_json_resolves_two_inline_buffers_and_keeps_original_uris() {
    use semio_plugin::{ArtifactInstanceOperationOwnerAliasRetirement,plugin_app_close_prelude::EmptyArtifactInstanceOperationOwner};

    let law: serde_json::Value = serde_json::from_str(include_str!("inline-buffers.json")).unwrap();
    let owner = ArtifactInstanceOperationOwnerHandle::new(Box::new(EmptyArtifactInstanceOperationOwner));
    let mut caller = OriginalWorkFixture::new();
    let grant = OriginalWorkFixture::stock();
    let mut command = GltfAnyEditCommand::Run {
        tool: "gltfImportFiles".into(),
        args: DslValue::object([
            ("name".into(), DslValue::String(law["name"].as_str().unwrap().into())),
            ("payload".into(), DslValue::String(law["payload"].as_str().unwrap().into())),
        ]),
    };
    let mut work = FileWork::default();
    stage_package(&mut work, &owner, &mut command, &mut caller);
    for at in 0..100_000 {
        if work.assembled_snapshot().is_some() {
            break;
        }
        caller.work_turn(grant, 4096, |cx| {
            work.prepare_package(cx)?;
            Ok(())
        }).unwrap();
        assert!(at < 99_999, "inline resources did not settle into a snapshot");
    }
    let snapshot = work.assembled_snapshot().unwrap();
    assert_eq!(snapshot.source_form, GltfSourceForm::Json);
    assert!(!snapshot.omitted_opaque_glb_chunks);
    assert_eq!(snapshot.buffers.len(), 2);
    for (ordinal, bytes) in snapshot.buffers.iter().enumerate() {
        let expected: Vec<u8> = law["bytes"][ordinal].as_array().unwrap().iter()
            .map(|value| value.as_u64().unwrap() as u8).collect();
        assert_eq!(bytes, &expected);
        assert_eq!(snapshot.document.buffers[ordinal].uri.as_deref(), law["originalUris"][ordinal].as_str());
    }
    caller.cancel().cancel_now();
    for at in 0..100_000 {
        if work.terminal_is_empty() {
            break;
        }
        caller.turn(grant, |cx| {
            work.close_step(cx)?;
            Ok(())
        }).unwrap();
        assert!(at < 99_999, "inline resource custody did not retire");
    }
    caller.retire_owned(command, grant);
    let mut alias = ArtifactInstanceOperationOwnerAliasRetirement::new(owner);
    for at in 0..100_000 {
        if alias.terminal_is_empty() {
            break;
        }
        caller.turn(grant, |cx| {
            alias.step(cx, grant).map_err(OriginalTurnFailure::from)?;
            Ok(())
        }).unwrap();
        assert!(at < 99_999, "mounted ownership did not retire");
    }
    caller.finish();
}

#[test]
fn archive_work_reports_real_progress_and_closes_before_its_original_source() {
    use semio_plugin::{ArtifactInstanceOperationOwnerAliasRetirement,plugin_app_close_prelude::EmptyArtifactInstanceOperationOwner};
    let law: serde_json::Value = serde_json::from_str(include_str!("archive-work.json")).unwrap();
    let epoch = law["epoch"].as_u64().unwrap();
    for case in law["cases"].as_array().unwrap() {
        let owner = ArtifactInstanceOperationOwnerHandle::new(Box::new(EmptyArtifactInstanceOperationOwner));
        let mut caller = OriginalWorkFixture::new(); let grant = OriginalWorkFixture::stock();
        let mut command = GltfAnyEditCommand::Run { tool: "gltfImportFiles".into(), args: DslValue::object([
            ("name".into(), DslValue::String(case["name"].as_str().unwrap().into())),
            ("payload".into(), DslValue::String(case["payload"].as_str().unwrap().into())),
        ]) };
        let mut work = FileWork::default(); stage_package(&mut work, &owner, &mut command, &mut caller);
        let original = work.transaction.files_mut().unwrap().as_ref().unwrap()[0].1.as_ptr();
        let denied = caller.work_turn(grant, 0, |cx| { cx.bind_original_source_epoch(epoch)?; work.prepare_package(cx) }).unwrap();
        assert!(matches!(denied, ArtifactCommandWorkStep::Pending { .. })); assert!(work.archive.empty(&work.receiver));
        let mut advances = 0;
        for _ in 0..100_000 {
            if work.assembled_snapshot().is_some() { break; }
            let step = caller.work_turn(grant, 4096, |cx| { cx.bind_original_source_epoch(epoch)?; work.prepare_package(cx) }).unwrap();
            match step {
                ArtifactCommandWorkStep::Progress { .. } => advances += 1,
                ArtifactCommandWorkStep::Pending { .. } => (),
                _ => panic!("archive preflight published an incomplete result"),
            }
        }
        let snapshot = work.assembled_snapshot().expect("archive assembly did not complete");
        assert!(advances > 0);
        let expected = if case["sourceForm"] == "glb" { GltfSourceForm::Glb } else { GltfSourceForm::Json };
        assert_eq!(snapshot.source_form, expected);
        if let Some(expected) = case["buffer"].as_array() {
            let expected: Vec<u8> = expected.iter().map(|byte| byte.as_u64().unwrap() as u8).collect();
            assert_eq!(snapshot.buffers.first(), Some(&expected));
        }
        if let Some(expected) = case["image"].as_str() {
            assert_eq!(snapshot.document.images[0].uri.as_deref(), Some(expected));
        }
        caller.work_turn(grant, 4096, |cx| {
            cx.bind_original_source_epoch(epoch)?;
            assert_eq!(work.source.source(cx)?.unwrap()[0].1.as_ptr(), original);
            Ok(())
        }).unwrap();
        caller.cancel().cancel_now();
        for _ in 0..100_000 {
            if work.terminal_is_empty() { break; }
            if !work.archive.empty(&work.receiver) { assert!(!work.source.empty()); }
            caller.turn(grant, |cx| { cx.bind_original_source_epoch(epoch)?; work.close_step(cx)?; Ok(()) }).unwrap();
        }
        assert!(work.terminal_is_empty()); caller.retire_owned(command, grant);
        let mut alias = ArtifactInstanceOperationOwnerAliasRetirement::new(owner);
        for _ in 0..100_000 {
            if alias.terminal_is_empty() { break; }
            caller.turn(grant, |cx| { alias.step(cx, grant).map_err(OriginalTurnFailure::from)?; Ok(()) }).unwrap();
        }
        assert!(alias.terminal_is_empty()); caller.finish();
    }
}

#[test]
fn retained_package_binds_a_loose_buffer_to_the_elected_archive_root() {
    use semio_plugin::{ArtifactInferenceSessionAccess, ArtifactInstanceOperationOwnerAliasRetirement, plugin_app_close_prelude::EmptyArtifactInstanceOperationOwner};
    let law: serde_json::Value = serde_json::from_str(include_str!("archive-work.json")).unwrap();
    let epoch = law["epoch"].as_u64().unwrap();
    let case = &law["mixed"];
    let key = case["sequence"].as_str().unwrap();
    let files = case["files"].as_array().unwrap();
    let owner = ArtifactInstanceOperationOwnerHandle::new(Box::new(EmptyArtifactInstanceOperationOwner));
    let mut caller = OriginalWorkFixture::new();
    let grant = OriginalWorkFixture::stock();
    let mut access = ArtifactInferenceSessionAccess::default();
    let begun = (0..10_000).any(|_| caller.work_turn(grant, 4096, |cx| {
        Ok(super::super::pending::with_session(&owner, &mut access, cx, |session, cx| session.begin_sequence(key, cx))?.unwrap_or(false))
    }).unwrap());
    assert!(begun);
    caller.retire_owned(access, grant);

    for (index, file) in files.iter().enumerate() {
        let mut command = GltfAnyEditCommand::Run { tool: "gltfImportFiles".to_owned(), args: DslValue::object([
            ("index".into(), DslValue::uint(index as u64)),
            ("total".into(), DslValue::uint(files.len() as u64)),
            ("pickSequence".into(), DslValue::String(key.to_owned())),
            ("mode".into(), DslValue::String("open".to_owned())),
            ("name".into(), DslValue::String(file["name"].as_str().unwrap().to_owned())),
            ("payload".into(), DslValue::String(file["payload"].as_str().unwrap().to_owned())),
        ]) };
        let mut work = FileWork::default();
        let outcome = stage_file(&mut work, &owner, &mut command, &mut caller);
        if index + 1 == files.len() {
            assert_eq!(outcome, FileOutcome::ReadyForAssembly);
            for _ in 0..100_000 {
                if work.assembled_snapshot().is_some() { break; }
                caller.work_turn(grant, 4096, |cx| {
                    cx.bind_original_source_epoch(epoch)?;
                    work.prepare_package(cx)?;
                    Ok(())
                }).unwrap();
            }
            let snapshot = work.assembled_snapshot().expect("mixed package did not reach typed admission");
            let expected: Vec<u8> = case["buffer"].as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as u8).collect();
            assert_eq!(snapshot.buffers.first(), Some(&expected));
            assert_eq!(snapshot.document.buffers[0].uri, None);
            assert_eq!(snapshot.document.images[0].uri.as_deref(), case["image"].as_str());
        } else {
            assert_eq!(outcome, FileOutcome::Staged);
        }
        for _ in 0..100_000 {
            if work.terminal_is_empty() { break; }
            caller.turn(grant, |cx| { cx.bind_original_source_epoch(epoch)?; work.close_step(cx)?; Ok(()) }).unwrap();
        }
        assert!(work.terminal_is_empty());
        caller.retire_owned(command, grant);
    }

    let mut access = ArtifactInferenceSessionAccess::default();
    let ended = (0..10_000).any(|_| caller.work_turn(grant, 4096, |cx| {
        Ok(super::super::pending::with_session(&owner, &mut access, cx, |session, cx| session.end_sequence(key, true, cx))?.unwrap_or(false))
    }).unwrap());
    assert!(ended);
    caller.retire_owned(access, grant);
    let mut alias = ArtifactInstanceOperationOwnerAliasRetirement::new(owner);
    for _ in 0..100_000 {
        if alias.terminal_is_empty() { break; }
        caller.turn(grant, |cx| { alias.step(cx, grant).map_err(OriginalTurnFailure::from)?; Ok(()) }).unwrap();
    }
    assert!(alias.terminal_is_empty());
    caller.finish();
}

#[test]
fn direct_external_resources_reuse_released_document_and_finish_package(){
 use semio_plugin::{ArtifactInstanceOperationOwnerAliasRetirement,plugin_app_close_prelude::EmptyArtifactInstanceOperationOwner};
 use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::import_package;
 let law:serde_json::Value=serde_json::from_str(include_str!("direct-external.json")).unwrap();
 for row in law["cases"].as_array().unwrap(){for cancel in [false,true]{
  let owner=ArtifactInstanceOperationOwnerHandle::new(Box::new(EmptyArtifactInstanceOperationOwner));let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();
  let name=row["name"].as_str().unwrap();let bytes:Vec<u8>=row["bytes"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect();
  let oracle=import_package(vec![(name.to_owned(),bytes.clone())]).unwrap();
  let mut command=GltfAnyEditCommand::Run{tool:"gltfImportFiles".into(),args:DslValue::object([("name".into(),DslValue::String(name.into())),("payload".into(),DslValue::String(row["payload"].as_str().unwrap().into()))])};let mut work=FileWork::default();stage_package(&mut work,&owner,&mut command,&mut caller);
  let mut address=None;let mut archive_seen=false;let mut denied=false;
  for turn in 0..200_000{
   if let Some(document)=work.receiver.output(){let pointer=document as *const _ as usize;assert_eq!(*address.get_or_insert(pointer),pointer)}
   if !denied && !work.archive.started() && work.direct_resources.result()==Some(DirectResourceOutcome::Package){
    let admitted=caller.work_turn(Default::default(),4096,|cx|work.archive.begin_released(&work.source,&work.wire,&work.receiver,cx)).unwrap();assert!(!admitted&&!work.archive.started());denied=true;
   }
   if work.archive.started(){archive_seen=true;assert!(!work.direct.ready());if cancel&&turn>300{break}}
   if work.assembled_snapshot().is_some(){break}
   caller.work_turn(grant,4096,|cx|{work.prepare_package(cx)?;Ok(())}).unwrap();assert!(turn<199_999,"direct package did not settle");
  }
  assert!(address.is_some()&&archive_seen&&denied);
  if !cancel{let snapshot=work.assembled_snapshot().expect("direct package snapshot");assert_eq!(snapshot.document,oracle.document);assert_eq!(snapshot.buffers,oracle.buffers);assert_eq!(snapshot.source_form,oracle.source_form);
   match row["kind"].as_str().unwrap(){"self-buffer"=>{assert_eq!(snapshot.buffers[0],bytes);assert!(snapshot.document.buffers[0].uri.is_none());assert_eq!(snapshot.document.images[0].uri.as_deref(),Some("missing.png"))},"missing"=>{assert!(snapshot.buffers[0].is_empty());assert_eq!(snapshot.document.buffers[0].uri.as_deref(),Some("missing.bin"))},"self-image-bin"=>{assert_eq!(snapshot.buffers[0],[1,2,3]);assert!(snapshot.document.images[0].uri.as_deref().unwrap().starts_with("data:application/octet-stream;base64,"))},_=>panic!("fixture kind")}
   if row["kind"]=="missing"{let pointer=work.assembled_snapshot().unwrap() as *const _ as usize;let mut refused=false;for _ in 0..100_000{match caller.work_turn(grant,4096,|cx|work.prepare_publication(cx)){Ok(_)=>{},Err(error)=>{caller.retire_owned(error,grant);refused=true;break}}}assert!(refused);assert_eq!(work.assembled_snapshot().unwrap() as *const _ as usize,pointer);assert!(work.publication.empty());}
  }else{caller.cancel().cancel_now();}
  for _ in 0..100_000{if work.terminal_is_empty(){break}caller.turn(grant,|cx|{work.close_step(cx)?;Ok(())}).unwrap()}assert!(work.terminal_is_empty());caller.retire_owned(command,grant);
  let mut alias=ArtifactInstanceOperationOwnerAliasRetirement::new(owner);for _ in 0..100_000{if alias.terminal_is_empty(){break}caller.turn(grant,|cx|{alias.step(cx,grant).map_err(OriginalTurnFailure::from)?;Ok(())}).unwrap()}assert!(alias.terminal_is_empty());caller.finish();
 }}
}
