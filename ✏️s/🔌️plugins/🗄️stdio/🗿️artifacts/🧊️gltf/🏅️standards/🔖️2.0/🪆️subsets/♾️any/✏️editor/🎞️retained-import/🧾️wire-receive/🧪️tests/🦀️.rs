//! 🧪️ Borrowed glTF wire bytes reach the typed original owner and release through its initiating context.
#[path = "archive-root-directory.rs"]
mod archive_root_directory;
use super::*;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfDocument;

const LIMITS: JsonReadLimits = JsonReadLimits {
    maximum_bytes: 4096,
    maximum_allocation_bytes: 1 << 20,
    maximum_depth: 64,
    maximum_items: 4096,
};

#[test]
fn original_gltf_wire_parses_and_drains_each_cancellation_prefix() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("wire.json")).unwrap();
    for accepted in [true, false] {
        let cases = corpus[if accepted { "valid" } else { "invalid" }].as_array().unwrap();
        for case in cases {
            let input = case.as_str().unwrap();
            let oracle = semio_framework_pack_json::from_json_str::<GltfDocument>(
                input,
                semio_framework_pack_json::JsonMemberPolicy::Reject,
            );
            assert_eq!(oracle.is_ok(), accepted);
            let cuts = corpus["cancelAfterTurns"].as_array().unwrap().iter()
                .map(|value| Some(value.as_u64().unwrap() as usize)).chain([None]);
            for cut in cuts {
                let mut caller = OriginalWorkFixture::new();
                let mut receiver = WireReceive::<GltfDocument>::new(LIMITS);
                let grant = OriginalWorkFixture::stock();
                let mut failed = false;
                let mut failure = None;
                for turn in 0..100_000 {
                    if cut == Some(turn) || receiver.output().is_some() || failed {
                        break;
                    }
                    if let Err(error) = caller.work_turn(grant, 4096, |cx| receiver.advance(input.as_bytes(), cx)) {
                        failed = true;
                        failure = Some(format!("{error:?}"));
                        caller.retire_owned(error, grant);
                    }
                    assert!(turn < 99_999, "original JSON did not settle");
                }
                if cut.is_none() {
                    assert_eq!(failed, !accepted, "input {input:?}: {failure:?}");
                    assert_eq!(receiver.output(), oracle.as_ref().ok());
                }
                caller.cancel().cancel_now();
                for turn in 0..100_000 {
                    if receiver.terminal_is_empty() {
                        break;
                    }
                    caller.turn(grant, |cx| {
                        receiver.close_demands(cx.retained_grant().maximum_copy_bytes)?;
                        receiver.close(cx)?;
                        Ok(())
                    }).unwrap();
                    assert!(turn < 99_999, "original JSON did not retire");
                }
                assert!(receiver.output().is_none());
                caller.finish();
            }
        }
    }
}

#[test]
fn an_unconfirmed_typed_candidate_is_never_exposed(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("wire.json")).unwrap();let input=fixture["valid"][0].as_str().unwrap();let document:GltfDocument=semio_framework_pack_json::from_json_str(input,semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();let mut receiver=WireReceive::<GltfDocument>::new(LIMITS);receiver.output=ControlledRetirement::retain(document);assert!(receiver.output().is_none());let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();assert!(caller.work_turn(grant,4096,|cx|{receiver.advance(input.as_bytes(),cx)?;Ok(())}).is_err());assert!(receiver.output().is_none());for _ in 0..100000{if receiver.terminal_is_empty(){break}caller.turn(grant,|cx|{receiver.close(cx)?;Ok(())}).unwrap()}assert!(receiver.terminal_is_empty());caller.finish();
}

#[test]
fn confirmed_document_survives_funded_wire_release(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("wire.json")).unwrap();let input=fixture["valid"][0].as_str().unwrap().to_owned();let oracle:GltfDocument=semio_framework_pack_json::from_json_str(&input,semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();let mut receiver=WireReceive::<GltfDocument>::new(LIMITS);for _ in 0..100000{if receiver.output().is_some(){break}caller.work_turn(grant,4096,|cx|{receiver.advance(input.as_bytes(),cx)?;Ok(())}).unwrap()}assert_eq!(receiver.output(),Some(&oracle));assert!(!receiver.wire_released());assert!(receiver.release_proof().is_none());let mut denied=grant;denied.maximum_items=0;caller.turn(denied,|cx|{assert!(!receiver.finish_wire(cx)?);Ok(())}).unwrap();assert!(!receiver.wire_released());assert_eq!(receiver.output(),Some(&oracle));for _ in 0..100000{if receiver.wire_released(){break}caller.turn(grant,|cx|{receiver.wire_close_demands(cx.retained_grant().maximum_copy_bytes)?;receiver.finish_wire(cx)?;Ok(())}).unwrap()}assert!(receiver.wire_released());assert!(receiver.release_proof().is_some());drop(input);assert_eq!(receiver.output(),Some(&oracle));caller.turn(grant,|cx|{receiver.close(cx)?;Ok(())}).unwrap();assert!(receiver.output().is_none());for _ in 0..100000{if receiver.terminal_is_empty(){break}caller.turn(grant,|cx|{receiver.close(cx)?;Ok(())}).unwrap()}assert!(receiver.terminal_is_empty());caller.finish();
}

#[test]
fn cancelling_full_close_hides_the_unpublished_document(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("wire.json")).unwrap();let input=fixture["valid"][0].as_str().unwrap();let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();let mut receiver=WireReceive::<GltfDocument>::new(LIMITS);for _ in 0..100000{if receiver.output().is_some(){break}caller.work_turn(grant,4096,|cx|{receiver.advance(input.as_bytes(),cx)?;Ok(())}).unwrap()}assert!(receiver.output().is_some());caller.cancel().cancel_now();let mut denied=grant;denied.maximum_items=0;caller.turn(denied,|cx|{receiver.close(cx)?;Ok(())}).unwrap();assert!(receiver.output().is_none());for _ in 0..100000{if receiver.terminal_is_empty(){break}caller.turn(grant,|cx|{receiver.close(cx)?;Ok(())}).unwrap()}assert!(receiver.terminal_is_empty());caller.finish();
}

#[test]
fn archived_json_reaches_the_editor_receiver_through_one_original_source() {
    use semio_framework_job::{Generation, Operation, OperationId, RevisionId};
    use semio_s_artifact_stdio_contract::testing::{original_grant, registered_job::Session};
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::{SourceArchive, StableSource};

    let corpus: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../🚪️io/🎬️scene-assembly/📦️package/🧵️intake/🧭️preflight/🧪️tests/multi.json"
    )).unwrap();
    let row = corpus["cases"].as_array().unwrap().iter().find(|row| row["name"] == "two-members").unwrap();
    let expected = row["members"][0]["content"].as_str().unwrap();
    let oracle = semio_framework_pack_json::from_json_str::<GltfDocument>(
        expected, semio_framework_pack_json::JsonMemberPolicy::Reject,
    ).unwrap();
    let archive: Vec<u8> = row["archive"].as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect();

    for cancel_after in [Some(1), Some(7), None] {
        let mut session = Session::new(Operation::new(OperationId(103), RevisionId(1), Generation(1), 5));
        session.caller.bind_source_epoch(7);
        session.caller.retain_dispatch().unwrap();
        let grant = original_grant();
        let mut original = Some(vec![("model.zip".to_owned(), archive.clone())]);
        let mut source = StableSource::default();
        for _ in 0..1024 {
            if source.ready() { break; }
            session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| source.admit(&mut original, cx)).unwrap();
        }
        assert!(source.ready() && original.is_none());

        let mut package = SourceArchive::default();
        let selected = (0..100_000).find_map(|_| session.caller.turn_with_decoder(
            grant, &mut session.decoder, |cx| package.select(&source, 0, cx),
        ).unwrap());
        assert_eq!(selected, Some(0));
        let sidecar = row["members"][1]["path"].as_str().unwrap().as_bytes();
        let other_owner = sidecar.to_vec();
        assert!(session.caller.turn_with_decoder(Default::default(), &mut session.decoder, |cx| {
            package.find_path(&source, 0, sidecar, cx)
        }).unwrap().is_none());
        for _ in 0..2 {
            assert!(session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| {
                package.find_path(&source, 0, sidecar, cx)
            }).unwrap().is_none());
        }
        assert!(session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| {
            package.find_path(&source, 0, &other_owner, cx)
        }).is_err());
        assert_eq!((0..1024).find_map(|_| session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| {
            package.find_path(&source, 0, sidecar, cx)
        }).unwrap()), Some(Some(1)));
        assert_eq!((0..1024).find_map(|_| session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| {
            package.find_path(&source, 0, b"textures/missing.bin", cx)
        }).unwrap()), Some(None));
        let length = (0..1024).find_map(|_| session.caller.turn_with_decoder(
            grant, &mut session.decoder, |cx| package.member_len(&source, 0, cx),
        ).unwrap()).unwrap();
        assert_eq!(length, expected.len());
        assert!((0..1024).any(|_| session.caller.turn_with_decoder(
            grant, &mut session.decoder, |cx| package.begin_wire(&source, 0, 0..length, cx),
        ).unwrap()));
        assert!((0..1024).any(|_| session.caller.turn_with_decoder(
            grant, &mut session.decoder, |cx| package.advance_wire(&source, 0, cx),
        ).unwrap()));

        let mut receiver = WireReceive::<GltfDocument>::new(LIMITS);
        let mut address = None;
        for turn in 0..100_000 {
            if cancel_after == Some(turn) || receiver.output().is_some() { break; }
            session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| {
                let wire = package.wire(&source, 0, cx)?.unwrap();
                assert_eq!(wire, expected.as_bytes());
                let pointer = wire.as_ptr();
                assert_eq!(*address.get_or_insert(pointer), pointer);
                receiver.advance(wire, cx)
            }).unwrap();
        }
        assert!(address.is_some());
        if cancel_after.is_none() {
            assert_eq!(receiver.output(), Some(&oracle));
            assert!(receiver.release_proof().is_none());
            assert!((0..100_000).any(|_| session.caller.turn_with_decoder(
                grant, &mut session.decoder, |cx| receiver.finish_wire(cx),
            ).unwrap()));
            let proof = receiver.release_proof().unwrap();
            assert!(session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| {
                let wire = package.wire(&source, 0, cx)?.unwrap();
                Ok(proof.matches(wire, cx))
            }).unwrap());
        } else {
            if cancel_after == Some(1) {
                assert!(session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| {
                    package.find_path(&source, 0, sidecar, cx)
                }).unwrap().is_none());
            }
            session.caller.cancel().cancel_now();
            for _ in 0..100_000 {
                if receiver.terminal_is_empty() { break; }
                session.caller.retirement_turn_with_decoder(grant, &mut session.decoder, |cx| receiver.close(cx)).unwrap();
            }
            assert!(receiver.terminal_is_empty());
        }
        for _ in 0..100_000 {
            if package.empty() { break; }
            session.caller.retirement_turn_with_decoder(grant, &mut session.decoder, |cx| package.close(&source, 0, cx)).unwrap();
        }
        assert!(package.empty());
        if cancel_after.is_none() { assert_eq!(receiver.output(), Some(&oracle)); }
        for _ in 0..100_000 {
            if receiver.terminal_is_empty() { break; }
            session.caller.retirement_turn_with_decoder(grant, &mut session.decoder, |cx| receiver.close(cx)).unwrap();
        }
        assert!(receiver.terminal_is_empty());
        for _ in 0..4096 {
            if source.empty() { break; }
            session.caller.retirement_turn_with_decoder(grant, &mut session.decoder, |cx| source.close(cx)).unwrap();
        }
        assert!(source.empty());
        session.finish();
    }
}

#[test]
fn archived_glb_json_reaches_the_editor_receiver_through_one_original_source(){
    use semio_framework_job::{Generation,Operation,OperationId,RevisionId};
    use semio_s_artifact_stdio_contract::testing::{original_grant,registered_job::Session};
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::{SourceArchive,StableSource,retirement_step};
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSourceForm;
    use super::super::{buffer_rows::BufferRows,snapshot_candidate::SnapshotCandidate};

    let law:serde_json::Value=serde_json::from_str(include_str!("archive-glb.json")).unwrap();
    let glb_law:serde_json::Value=serde_json::from_str(include_str!("../../../../🚪️io/🎬️scene-assembly/📦️package/🪟️glb-layout/root-layout-fixture.json")).unwrap();
    let glb=glb_law["cases"].as_array().unwrap().iter().find(|row|row["name"]=="json-bin").unwrap();
    let bytes:Vec<u8>=glb["bytes"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect();
    let extent=|value:&serde_json::Value|value[0].as_u64().unwrap() as usize..value[1].as_u64().unwrap() as usize;
    let json=extent(&law["json"]);let bin=extent(&law["bin"]);assert_eq!(&bytes[bin.clone()],[1,2,3,0]);
    let oracle:GltfDocument=semio_framework_pack_json::from_json_str(std::str::from_utf8(&bytes[json.clone()]).unwrap(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert_eq!(oracle.buffers.len(),1);assert_eq!(oracle.buffers[0].byte_length,3);assert!(oracle.buffers[0].uri.is_none());
    for row in law["cases"].as_array().unwrap(){
        let archive:Vec<u8>=row["archive"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect();
        for (cancel_after,cancel_bin) in [(Some(1),false),(Some(7),false),(None,true),(None,false)]{
            let mut session=Session::new(Operation::new(OperationId(103),RevisionId(1),Generation(1),5));
            session.caller.bind_source_epoch(7);session.caller.retain_dispatch().unwrap();let grant=original_grant();
            let mut original=Some(vec![("model.zip".to_owned(),archive.clone())]);let mut source=StableSource::default();
            for _ in 0..1024{if source.ready(){break}session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|source.admit(&mut original,cx)).unwrap();}
            assert!(source.ready()&&original.is_none());
            let mut foreign_input=Some(vec![("other.zip".to_owned(),archive.clone())]);let mut foreign=StableSource::default();
            for _ in 0..1024{if foreign.ready(){break}session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|foreign.admit(&mut foreign_input,cx)).unwrap();}
            assert!(foreign.ready()&&foreign_input.is_none());
            let mut package=SourceArchive::default();
            let selected=(0..100_000).find_map(|_|session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|package.select(&source,0,cx)).unwrap());
            assert_eq!(selected,Some(law["selectedOrdinal"].as_u64().unwrap() as usize));
            assert!(session.caller.turn_with_decoder(Default::default(),&mut session.decoder,|cx|package.glb_layout(&source,0,cx)).unwrap().is_none());
            let layout=(0..100_000).find_map(|_|session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|package.glb_layout(&source,0,cx)).unwrap()).expect("selected GLB layout");
            assert_eq!(layout.json,json);assert_eq!(layout.bin,Some(bin.clone()));
            session.caller.bind_source_epoch(8);
            assert!(session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|package.glb_layout(&source,0,cx)).unwrap().is_none());
            session.caller.bind_source_epoch(7);
            assert!(session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|package.glb_layout(&source,0,cx)).is_err());
            session.caller.bind_source_epoch(8);
            let mut bin_output=ControlledRetirement::<Vec<u8>>::empty();
            let mut bin_address=None;
            if cancel_after.is_none(){
                assert!(session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|package.wire(&source,0,cx).map(|wire|wire.is_none())).unwrap());
                assert!(session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|package.begin_bin(&foreign,0,3,cx)).is_err());
                assert!(session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|package.begin_bin(&source,1,3,cx)).is_err());
                for invalid in [0,5]{assert!(session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|package.begin_bin(&source,0,invalid,cx)).is_err());}
                assert!(!session.caller.turn_with_decoder(Default::default(),&mut session.decoder,|cx|package.begin_bin(&source,0,3,cx)).unwrap());
                assert!((0..1024).any(|_|session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|package.begin_bin(&source,0,3,cx)).unwrap()));
                let no_capacity=semio_framework_value::RetainedCloneGrant{maximum_capacity_bytes:0,..grant};
                for _ in 0..8{assert!(!session.caller.turn_with_decoder(no_capacity,&mut session.decoder,|cx|package.advance_bin(&source,0,&mut bin_output,cx)).unwrap());}
                assert!(bin_output.original().is_none());
                if !cancel_bin{
                    assert!((0..100_000).any(|_|session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|package.advance_bin(&source,0,&mut bin_output,cx)).unwrap()));
                    assert_eq!(bin_output.original().unwrap().as_slice(),[1,2,3]);
                    bin_address=Some(bin_output.original().unwrap().as_ptr() as usize);
                }
                assert!(session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|package.wire(&source,0,cx).map(|wire|wire.is_none())).unwrap());
            }
            let wrong=json.start+1..json.end;
            assert!(session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|package.begin_wire(&source,0,wrong,cx)).is_err());
            assert!((0..1024).any(|_|session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|package.begin_wire(&source,0,json.clone(),cx)).unwrap()));
            assert!(!session.caller.turn_with_decoder(Default::default(),&mut session.decoder,|cx|package.advance_wire(&source,0,cx)).unwrap());
            let no_capacity=semio_framework_value::RetainedCloneGrant{maximum_capacity_bytes:0,..grant};
            for _ in 0..8{assert!(!session.caller.turn_with_decoder(no_capacity,&mut session.decoder,|cx|package.advance_wire(&source,0,cx)).unwrap());}
            assert!((0..100_000).any(|_|session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|package.advance_wire(&source,0,cx)).unwrap()));
            let mut receiver=WireReceive::<GltfDocument>::new(LIMITS);let mut address=None;
            let mut rows=BufferRows::new(1,1<<20);let mut candidate=SnapshotCandidate::default();
            for turn in 0..100_000{
                if cancel_after==Some(turn)||receiver.output().is_some(){break}
                session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|{
                    let wire=package.wire(&source,0,cx)?.unwrap();assert_eq!(wire,&bytes[json.clone()]);
                    assert_eq!(*address.get_or_insert(wire.as_ptr()),wire.as_ptr());receiver.advance(wire,cx)
                }).unwrap();
            }
            assert!(address.is_some());
            if cancel_after.is_none(){
                assert_eq!(receiver.output(),Some(&oracle));assert!(receiver.release_proof().is_none());
                assert!((0..100_000).any(|_|session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|receiver.finish_wire(cx)).unwrap()));
                let proof=receiver.release_proof().unwrap();
                assert!(session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|{let wire=package.wire(&source,0,cx)?.unwrap();Ok(proof.matches(wire,cx))}).unwrap());
                if cancel_bin{
                    session.caller.cancel().cancel_now();
                    for _ in 0..100_000{if receiver.terminal_is_empty(){break}session.caller.retirement_turn_with_decoder(grant,&mut session.decoder,|cx|receiver.close(cx)).unwrap();}
                    assert!(receiver.terminal_is_empty());
                }else{
                    assert!((0..100_000).any(|_|session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|rows.prepare(cx)).unwrap()));
                    assert!((0..100_000).any(|_|session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|rows.append(0,bin_output.original_mut().unwrap(),cx)).unwrap()));
                    assert_eq!(rows.output().unwrap()[0].as_ptr() as usize,bin_address.unwrap());
                    assert!((0..100_000).any(|_|session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|{
                        let document=receiver.released_slot(cx).unwrap();let buffers=rows.settled_slot(cx).unwrap();
                        candidate.advance(document,buffers,GltfSourceForm::Glb,false,cx)
                    }).unwrap()));
                    let snapshot=candidate.output().unwrap();assert_eq!(snapshot.document,oracle);assert_eq!(snapshot.source_form,GltfSourceForm::Glb);
                    assert_eq!(snapshot.buffers[0].as_slice(),[1,2,3]);assert_eq!(snapshot.buffers[0].as_ptr() as usize,bin_address.unwrap());
                }
            }else{
                session.caller.cancel().cancel_now();
                for _ in 0..100_000{if receiver.terminal_is_empty(){break}session.caller.retirement_turn_with_decoder(grant,&mut session.decoder,|cx|receiver.close(cx)).unwrap();}
                assert!(receiver.terminal_is_empty());
            }
            for _ in 0..100_000{if package.empty(){break}session.caller.retirement_turn_with_decoder(grant,&mut session.decoder,|cx|package.close(&source,0,cx)).unwrap();}
            assert!(package.empty());
            if cancel_after.is_none()&&!cancel_bin{let snapshot=candidate.output().unwrap();assert_eq!(snapshot.document,oracle);assert_eq!(snapshot.source_form,GltfSourceForm::Glb);assert_eq!(snapshot.buffers[0].as_ptr() as usize,bin_address.unwrap());}
            for _ in 0..100_000{if candidate.empty(){break}session.caller.retirement_turn_with_decoder(grant,&mut session.decoder,|cx|candidate.close(cx)).unwrap();}
            assert!(candidate.empty());
            for _ in 0..100_000{if rows.empty(){break}session.caller.retirement_turn_with_decoder(grant,&mut session.decoder,|cx|rows.close(cx)).unwrap();}
            assert!(rows.empty());
            for _ in 0..100_000{if bin_output.terminal_is_empty(){break}session.caller.retirement_turn_with_decoder(grant,&mut session.decoder,|cx|retirement_step(&mut bin_output,cx)).unwrap();}
            assert!(bin_output.terminal_is_empty());
            for _ in 0..100_000{if receiver.terminal_is_empty(){break}session.caller.retirement_turn_with_decoder(grant,&mut session.decoder,|cx|receiver.close(cx)).unwrap();}
            assert!(receiver.terminal_is_empty());
            for _ in 0..4096{if source.empty(){break}session.caller.retirement_turn_with_decoder(grant,&mut session.decoder,|cx|source.close(cx)).unwrap();}
            assert!(source.empty());
            for _ in 0..4096{if foreign.empty(){break}session.caller.retirement_turn_with_decoder(grant,&mut session.decoder,|cx|foreign.close(cx)).unwrap();}
            assert!(foreign.empty());session.finish();
        }
    }
}

#[test]
fn archived_glb_layout_and_wire_copy_cancel_without_publication(){
    use semio_framework_job::{Generation,Operation,OperationId,RevisionId};
    use semio_s_artifact_stdio_contract::testing::{original_grant,registered_job::Session};
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::{SourceArchive,StableSource};
    let law:serde_json::Value=serde_json::from_str(include_str!("archive-glb.json")).unwrap();
    for row in law["cases"].as_array().unwrap(){
        let archive:Vec<u8>=row["archive"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect();
        for during_copy in [false,true]{
            let mut session=Session::new(Operation::new(OperationId(103),RevisionId(1),Generation(1),5));
            session.caller.bind_source_epoch(7);session.caller.retain_dispatch().unwrap();let grant=original_grant();
            let mut original=Some(vec![("model.zip".to_owned(),archive.clone())]);let mut source=StableSource::default();
            for _ in 0..1024{if source.ready(){break}session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|source.admit(&mut original,cx)).unwrap();}
            assert!(source.ready());let mut package=SourceArchive::default();
            let selected=(0..100_000).find_map(|_|session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|package.select(&source,0,cx)).unwrap());
            assert_eq!(selected,Some(law["selectedOrdinal"].as_u64().unwrap() as usize));
            if during_copy{
                let layout=(0..100_000).find_map(|_|session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|package.glb_layout(&source,0,cx)).unwrap()).unwrap();
                assert!((0..1024).any(|_|session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|package.begin_wire(&source,0,layout.json.clone(),cx)).unwrap()));
                assert!(!session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|package.advance_wire(&source,0,cx)).unwrap());
                assert!(session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|package.wire(&source,0,cx)).unwrap().is_none());
            }else{
                assert!(session.caller.turn_with_decoder(grant,&mut session.decoder,|cx|package.glb_layout(&source,0,cx)).unwrap().is_none());
            }
            session.caller.cancel().cancel_now();
            for _ in 0..100_000{if package.empty(){break}session.caller.retirement_turn_with_decoder(grant,&mut session.decoder,|cx|package.close(&source,0,cx)).unwrap();}
            assert!(package.empty());
            for _ in 0..4096{if source.empty(){break}session.caller.retirement_turn_with_decoder(grant,&mut session.decoder,|cx|source.close(cx)).unwrap();}
            assert!(source.empty());session.finish();
        }
    }
}

#[test]
fn asset_version_pages_gate_wire_release() {
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::read_gltf_document;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("asset-version.json")).unwrap();
    let grant = OriginalWorkFixture::stock();
    for case in fixture.as_array().unwrap() {
        let version = case["prefix"].as_str().unwrap().repeat(case["repeat"].as_u64().unwrap() as usize)
            + case["suffix"].as_str().unwrap();
        let mut asset = serde_json::json!({ "version": version });
        if let Some(minimum) = case["minimum"].as_str() {
            asset["minVersion"] = serde_json::Value::String(minimum.to_owned());
        }
        let input = serde_json::to_vec(&serde_json::json!({ "asset": asset })).unwrap();
        let accept = case["accept"].as_bool().unwrap();
        assert_eq!(read_gltf_document(&input).is_ok(), accept, "{}", case["name"]);
        let mut caller = OriginalWorkFixture::new();
        let mut receiver = WireReceive::<GltfDocument>::new(LIMITS);
        for _ in 0..100_000 {
            if receiver.output().is_some() { break; }
            caller.work_turn(grant, 4096, |cx| { receiver.advance(&input, cx)?; Ok(()) }).unwrap();
        }
        assert!(receiver.output().is_some());
        let mut short = grant;
        short.maximum_copy_bytes = std::mem::size_of::<GltfAssetVersionCheck>() - 1;
        caller.work_turn(short, 4096, |cx| {
            assert!(!receiver.finish_wire(cx)?);
            assert_eq!(receiver.version_check, GltfAssetVersionCheck::default());
            assert!(receiver.release_proof().is_none());
            Ok(())
        }).unwrap();
        if case["repeat"].as_u64().unwrap() > 0 {
            caller.work_turn(grant, 4096, |cx| {
                let mut expected = GltfAssetVersionCheck::default();
                for _ in 0..128 {
                    assert_eq!(expected.advance(&receiver.output().unwrap().asset), Ok(false));
                }
                assert!(!receiver.finish_wire(cx)?);
                assert_eq!(receiver.version_check, expected);
                assert!(receiver.release_proof().is_none());
                Ok(())
            }).unwrap();
        }
        let mut result = None;
        for _ in 0..100_000 {
            result = caller.work_turn(grant, 4096, |cx| Ok(match receiver.finish_wire(cx) {
                Ok(true) => Some(true),
                Ok(false) => None,
                Err(_) => Some(false),
            })).unwrap();
            if result.is_some() { break; }
        }
        assert_eq!(result, Some(accept));
        assert_eq!(receiver.release_proof().is_some(), accept);
        for _ in 0..100_000 {
            if receiver.terminal_is_empty() { break; }
            caller.turn(grant, |cx| { receiver.close(cx)?; Ok(()) }).unwrap();
        }
        assert!(receiver.terminal_is_empty());
        caller.finish();
    }
}
