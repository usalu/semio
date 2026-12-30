//! 🧪️ The retained command hook receives the original input under work custody.
use super::*;
use semio_framework_value::DslValue;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
#[test]
fn receives_the_actual_original_file_command(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🧪️tests/fixture.json")).unwrap();let payload=fixture["cases"][0]["payload"].as_str().unwrap().to_owned();let pointer=payload.as_ptr();let mut command=GltfAnyEditCommand::Run{tool:"gltfImportFiles".into(),args:DslValue::object([("payload".into(),DslValue::String(payload))])};let mut work=FileWork::default();let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();caller.work_turn(grant,0,|cx|{assert!(!work.receive_original_command(&mut command,cx)?);Ok(())}).unwrap();let GltfAnyEditCommand::Run{args,..}=&command else{panic!()};assert_eq!(args.get("payload").unwrap().as_str().unwrap().as_ptr(),pointer);
 for _ in 0..1000{if work.transaction.received(){break}caller.work_turn(grant,4096,|cx|{work.receive_original_command(&mut command,cx)?;Ok(())}).unwrap()}assert!(work.transaction.received());for _ in 0..10000{if work.terminal_is_empty(){break}caller.turn(grant,|cx|{work.close_step(cx)?;Ok(())}).unwrap()}assert!(work.terminal_is_empty());caller.retire_owned(command,grant);caller.finish();
}

fn stage_package(work:&mut FileWork,owner:&ArtifactInstanceOperationOwnerHandle,command:&mut GltfAnyEditCommand,caller:&mut OriginalWorkFixture){let grant=OriginalWorkFixture::stock();for _ in 0..10000{if work.transaction.received(){break}caller.work_turn(grant,4096,|cx|{work.receive_original_command(command,cx)?;Ok(())}).unwrap()}for _ in 0..100000{let mut ready=false;caller.work_turn(grant,4096,|cx|{ready=matches!(work.transaction.step(owner,command,cx)?,FileOutcome::ReadyForAssembly);Ok(())}).unwrap();if ready{return}}panic!("staged package did not settle")}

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
            let bytes = &work.direct_file_mut(cx).unwrap().as_ref().unwrap().1;
            assert_eq!(bytes.as_ptr(), pointer);
            assert_eq!(bytes.capacity(), capacity);
            if expected == DirectResourceOutcome::Bin {
                let bin: Vec<u8> = case["bin"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
                assert_eq!(bytes, &bin);
            } else {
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
        assert!(matches!(denied, ArtifactCommandWorkStep::Pending { .. })); assert!(work.archive.empty());
        let mut advances = 0;
        for _ in 0..100_000 {
            if work.archive.confirmed() { break; }
            let step = caller.work_turn(grant, 4096, |cx| { cx.bind_original_source_epoch(epoch)?; work.prepare_package(cx) }).unwrap();
            match step {
                ArtifactCommandWorkStep::Progress { .. } => advances += 1,
                ArtifactCommandWorkStep::Pending { .. } => (),
                _ => panic!("archive preflight published an incomplete result"),
            }
        }
        assert!(work.archive.confirmed() && advances > 0);
        caller.work_turn(grant, 4096, |cx| {
            cx.bind_original_source_epoch(epoch)?;
            assert_eq!(work.source.source(cx)?.unwrap()[0].1.as_ptr(), original);
            let step = work.prepare_package(cx)?;
            assert!(matches!(step, ArtifactCommandWorkStep::Pending { stage, .. } if stage == law["blockedStage"].as_str().unwrap()));
            Ok(())
        }).unwrap();
        assert!(work.document().is_none() && work.assembled_snapshot().is_none());
        caller.cancel().cancel_now();
        for _ in 0..100_000 {
            if work.terminal_is_empty() { break; }
            if !work.archive.empty() { assert!(!work.source.empty()); }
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
