//! 📚️ Captures the selected original directory from a real archive under the editor's test source.
use super::{GltfDocument, LIMITS, WireReceive};
use super::super::super::{buffer_rows::BufferRows, snapshot_candidate::SnapshotCandidate};
use semio_framework_value::{RetainedCloneProgress, retirement::controlled::ControlledRetirement};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::retirement_step;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSourceForm;
use semio_framework_job::{Generation, Operation, OperationId, RevisionId};
use semio_s_artifact_stdio_contract::testing::{original_grant, registered_job::Session};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::{SourceArchive, StableSource};

#[test]
fn captures_the_elected_nested_root_directory_and_can_cancel_partway() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("archive-directory.json")).unwrap();
    let archive: Vec<u8> = fixture["archive"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let expected = fixture["directory"].as_str().unwrap().as_bytes();
    for cancelled in [false, true] {
        let mut session = Session::new(Operation::new(OperationId(103), RevisionId(1), Generation(1), 5));
        session.caller.bind_source_epoch(7);
        session.caller.retain_dispatch().unwrap();
        let grant = original_grant();
        let mut original = Some(vec![("nested.zip".to_owned(), archive.clone()), ("foreign.zip".to_owned(), archive.clone())]);
        let mut source = StableSource::default();
        for _ in 0..1024 {
            if source.ready() { break; }
            session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| source.admit(&mut original, cx)).unwrap();
        }
        assert!(source.ready() && original.is_none());
        let mut package = SourceArchive::default();
        let root = (0..100_000).find_map(|_| session.caller.turn_with_decoder(
            grant, &mut session.decoder, |cx| package.select(&source, 0, cx),
        ).unwrap());
        assert_eq!(root, fixture["ordinal"].as_u64().map(|ordinal| ordinal as usize));
        assert!(!session.caller.turn_with_decoder(Default::default(), &mut session.decoder, |cx| {
            package.prepare_directory(&source, 0, cx)
        }).unwrap());
        assert!(session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| {
            package.prepare_directory(&source, 1, cx)
        }).is_err());

        let denied = semio_framework_value::RetainedCloneGrant { maximum_capacity_bytes: 0, ..grant };
        for _ in 0..8 {
            assert!(!session.caller.turn_with_decoder(denied, &mut session.decoder, |cx| {
                package.prepare_directory(&source, 0, cx)
            }).unwrap());
        }
        assert!(session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| package.directory(&source, 0, cx)).unwrap().is_none());
        let mut receiver = WireReceive::<GltfDocument>::new(LIMITS);
        let mut body = ControlledRetirement::<Vec<u8>>::empty();
        let mut retired_uri = ControlledRetirement::<String>::empty();
        let mut image_uri = ControlledRetirement::<String>::empty();
        let mut retired_image_uri = ControlledRetirement::<String>::empty();
        let mut rows = BufferRows::new(1, 1 << 20);
        let mut candidate = SnapshotCandidate::default();
        if cancelled {
            session.caller.cancel().cancel_now();
        } else {
            assert!((0..1024).any(|_| session.caller.turn_with_decoder(
                grant, &mut session.decoder, |cx| package.prepare_directory(&source, 0, cx),
            ).unwrap()));
            let a = session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| package.directory(&source, 0, cx)).unwrap().unwrap();
            let b = session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| package.directory(&source, 0, cx)).unwrap().unwrap();
            assert_eq!(a, expected);
            assert_eq!(a.as_ptr(), b.as_ptr());
            let length = (0..1024).find_map(|_| session.caller.turn_with_decoder(
                grant, &mut session.decoder, |cx| package.member_len(&source, 0, cx),
            ).unwrap()).unwrap();
            assert!((0..1024).any(|_| session.caller.turn_with_decoder(
                grant, &mut session.decoder, |cx| package.begin_wire(&source, 0, 0..length, cx),
            ).unwrap()));
            assert!((0..1024).any(|_| session.caller.turn_with_decoder(
                grant, &mut session.decoder, |cx| package.advance_wire(&source, 0, cx),
            ).unwrap()));
            assert!((0..100_000).any(|_| session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| {
                let wire = package.wire(&source, 0, cx)?.unwrap();
                receiver.advance(wire, cx)
            }).unwrap()));
            assert!((0..100_000).any(|_| session.caller.turn_with_decoder(
                grant, &mut session.decoder, |cx| receiver.finish_wire(cx),
            ).unwrap()));
            let document = receiver.output().unwrap();
            assert_eq!(document.buffers[0].uri.as_deref(), Some("textures/buf%66er.bin?rev=1#data"));
            assert!(session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| {
                package.find_buffer(&source, 0, document, 0, cx)
            }).unwrap().is_none());
            let other = document.clone();
            assert!(session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| {
                package.find_buffer(&source, 0, &other, 0, cx)
            }).is_err());
            assert_eq!((0..100_000).find_map(|_| session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| {
                package.find_buffer(&source, 0, document, 0, cx)
            }).unwrap()), Some(Some(2)));
            assert!(session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| {
                package.find_image(&source, 0, receiver.output().unwrap(), 0, cx)
            }).is_err());
            let mut oracle = receiver.output().unwrap().clone();
            oracle.buffers[0].uri = None;
            assert!(session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| {
                package.advance_buffer(&source, 0, &other, 0, rows.remaining_bytes(), &mut body, cx)
            }).is_err());
            assert!(session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| {
                package.advance_buffer(&source, 0, receiver.output().unwrap(), 1, rows.remaining_bytes(), &mut body, cx)
            }).is_err());
            assert!(!session.caller.turn_with_decoder(Default::default(), &mut session.decoder, |cx| {
                package.advance_buffer(&source, 0, receiver.output().unwrap(), 0, rows.remaining_bytes(), &mut body, cx)
            }).unwrap());
            assert!(body.original().is_none());
            let too_small = (0..100_000).any(|_| match session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| {
                package.advance_buffer(&source, 0, receiver.output().unwrap(), 0, 12, &mut body, cx)
            }) { Err(_) => true, Ok(false) => false, Ok(true) => panic!("short buffer budget delivered bytes") });
            assert!(too_small && body.original().is_none());
            assert!((0..100_000).any(|_| session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| {
                package.advance_buffer(&source, 0, receiver.output().unwrap(), 0, rows.remaining_bytes(), &mut body, cx)
            }).unwrap()));
            let bytes = body.original().unwrap();
            assert_eq!(bytes.as_slice(), b"sidecar bytes");
            let address = bytes.as_ptr() as usize;
            let mut duplicate = ControlledRetirement::<Vec<u8>>::empty();
            assert!(session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| {
                package.advance_buffer(&source, 0, receiver.output().unwrap(), 0, rows.remaining_bytes(), &mut duplicate, cx)
            }).is_err());
            assert!(duplicate.terminal_is_empty());
            assert!((0..100_000).any(|_| session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| {
                package.finish_buffer(&source, 0, receiver.output().unwrap(), 0, cx)
            }).unwrap()));
            assert!((0..100_000).any(|_| session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| rows.prepare(cx)).unwrap()));
            assert!((0..100_000).any(|_| session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| {
                rows.append(0, body.original_mut().unwrap(), cx)
            }).unwrap()));
            assert_eq!(rows.output().unwrap()[0].as_ptr() as usize, address);
            let image = &fixture["image"];
            let expected_uri = image["dataUri"].as_str().unwrap();
            oracle.images[0].uri = Some(expected_uri.to_owned());
            assert_eq!(receiver.output().unwrap().images[0].uri.as_deref(), image["uri"].as_str());
            assert_eq!((0..100_000).find_map(|_| session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| {
                package.find_image(&source, 0, receiver.output().unwrap(), 0, cx)
            }).unwrap()), Some(image["ordinal"].as_u64().map(|value| value as usize)));
            let image_limit = rows.remaining_bytes();
            assert!(!session.caller.turn_with_decoder(Default::default(), &mut session.decoder, |cx| {
                package.advance_image(&source, 0, receiver.output().unwrap(), 0, image_limit, &mut image_uri, cx)
            }).unwrap());
            assert!(image_uri.original().is_none());
            assert!((0..100_000).any(|_| session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| {
                package.advance_image(&source, 0, receiver.output().unwrap(), 0, image_limit, &mut image_uri, cx)
            }).unwrap()));
            let output = image_uri.original().unwrap();
            assert_eq!(output, expected_uri);
            let image_address = output.as_ptr() as usize;
            assert!((0..100_000).any(|_| session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| {
                package.finish_image(&source, 0, receiver.output().unwrap(), 0, cx)
            }).unwrap()));
            assert!(session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| {
                let demand = RetainedCloneProgress {
                    copied_items: 1, copied_bytes: 3 * std::mem::size_of::<Option<String>>(), ..Default::default()
                };
                if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0
                    || cx.retained_grant().maximum_depth == 0 || !demand.fits(cx.retained_grant()) { return Ok(false); }
                cx.consume_fuel(1);
                cx.consume_retained(demand)?;
                let document = receiver.released_slot(cx).unwrap().as_mut().unwrap();
                let new_uri = image_uri.original_slot_mut().unwrap().take();
                *retired_image_uri.original_slot_mut().unwrap() = std::mem::replace(&mut document.images[0].uri, new_uri);
                Ok(true)
            }).unwrap());
            assert_eq!(retired_image_uri.original().map(String::as_str), image["uri"].as_str());
            let uri_copy = 2 * std::mem::size_of::<Option<String>>();
            assert!(!session.caller.turn_with_decoder(Default::default(), &mut session.decoder, |cx| {
                let demand = RetainedCloneProgress { copied_items: 1, copied_bytes: uri_copy, ..Default::default() };
                if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || cx.retained_grant().maximum_depth == 0 || !demand.fits(cx.retained_grant()) { return Ok(false); }
                cx.consume_fuel(1); cx.consume_retained(demand)?;
                let document = receiver.released_slot(cx).unwrap().as_mut().unwrap();
                *retired_uri.original_slot_mut().unwrap() = document.buffers[0].uri.take();
                Ok(true)
            }).unwrap());
            assert!(session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| {
                let demand = RetainedCloneProgress { copied_items: 1, copied_bytes: uri_copy, ..Default::default() };
                if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || cx.retained_grant().maximum_depth == 0 || !demand.fits(cx.retained_grant()) { return Ok(false); }
                cx.consume_fuel(1); cx.consume_retained(demand)?;
                let document = receiver.released_slot(cx).unwrap().as_mut().unwrap();
                *retired_uri.original_slot_mut().unwrap() = document.buffers[0].uri.take();
                Ok(true)
            }).unwrap());
            assert_eq!(retired_uri.original().unwrap(), "textures/buf%66er.bin?rev=1#data");
            assert!((0..100_000).any(|_| session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| {
                candidate.advance(receiver.released_slot(cx).unwrap(), rows.settled_slot(cx).unwrap(), GltfSourceForm::Json, false, cx)
            }).unwrap()));
            let snapshot = candidate.output().unwrap();
            assert_eq!(snapshot.document.images[0].uri.as_ref().unwrap().as_ptr() as usize, image_address);
            assert_eq!(snapshot.document, oracle);
            assert_eq!(snapshot.source_form, GltfSourceForm::Json);
            assert_eq!(snapshot.buffers[0].as_slice(), b"sidecar bytes");
            assert_eq!(snapshot.buffers[0].as_ptr() as usize, address);
        }
        for _ in 0..100_000 {
            if package.empty() { break; }
            session.caller.retirement_turn_with_decoder(grant, &mut session.decoder, |cx| package.close(&source, 0, cx)).unwrap();
        }
        assert!(package.empty());
        for _ in 0..100_000 {
            if candidate.empty() { break; }
            session.caller.retirement_turn_with_decoder(grant, &mut session.decoder, |cx| candidate.close(cx)).unwrap();
        }
        assert!(candidate.empty());
        for _ in 0..100_000 {
            if rows.empty() { break; }
            session.caller.retirement_turn_with_decoder(grant, &mut session.decoder, |cx| rows.close(cx)).unwrap();
        }
        assert!(rows.empty());
        for _ in 0..100_000 {
            if body.terminal_is_empty() { break; }
            session.caller.retirement_turn_with_decoder(grant, &mut session.decoder, |cx| retirement_step(&mut body, cx)).unwrap();
        }
        assert!(body.terminal_is_empty());
        for _ in 0..100_000 {
            if retired_uri.terminal_is_empty() { break; }
            session.caller.retirement_turn_with_decoder(grant, &mut session.decoder, |cx| retirement_step(&mut retired_uri, cx)).unwrap();
        }
        assert!(retired_uri.terminal_is_empty());
        for owner in [&mut image_uri, &mut retired_image_uri] {
            for _ in 0..100_000 {
                if owner.terminal_is_empty() { break; }
                session.caller.retirement_turn_with_decoder(grant, &mut session.decoder, |cx| retirement_step(owner, cx)).unwrap();
            }
            assert!(owner.terminal_is_empty());
        }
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
