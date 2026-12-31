//! 🧪️ One admitted file table has one package-wide election and retirement.
use super::*;
use semio_framework_job::{Generation, Operation, OperationId, RevisionId};
use semio_s_artifact_stdio_contract::testing::{original_grant, registered_job::Session};
use crate::standards::v2_0::subsets::any::io::data_uri::decode_data_uri_at_most;

#[test]
fn original_package_election_uses_every_archive_and_loose_file() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("source-set-cases.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let mut session = Session::new(Operation::new(OperationId(103), RevisionId(1), Generation(1), 5));
        session.caller.bind_source_epoch(7);
        session.caller.retain_dispatch().unwrap();
        let grant = original_grant();
        let files = case["files"].as_array().unwrap().iter().map(|file| {
            let path = file["name"].as_str().unwrap().to_owned();
            let body = format!("data:application/octet-stream;base64,{}", file["data"].as_str().unwrap());
            (path, decode_data_uri_at_most(&body, 4096).unwrap().unwrap())
        }).collect();
        let mut original = Some(files);
        let mut source = StableSource::default();
        for _ in 0..1024 {
            if source.ready() { break; }
            session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| source.admit(&mut original, cx)).unwrap();
        }
        assert!(source.ready(), "{name}");
        let mut package = SourceArchiveSet::default();
        let mut outcome = None;
        for _ in 0..100_000 {
            match session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| package.select(&source, cx)) {
                Ok(None) => {}
                Ok(Some(member)) => { outcome = Some(Ok(member)); break; }
                Err(error) => { outcome = Some(Err(error)); break; }
            }
        }
        let outcome = outcome.unwrap_or_else(|| panic!("{name} did not reach election or refusal"));
        if let Some(expected) = case["ordinal"].as_u64() {
            assert_eq!(outcome.unwrap(), expected as usize, "{name}");
            assert!(package.selected().is_some(), "{name}");
        } else {
            let refusal = outcome.expect_err(name);
            let error = refusal.primary_value().expect("package election must report an original value refusal");
            assert_eq!(error.kind, semio_framework_value::ValueRefusalKind::InvalidValue, "{name}");
            assert!(error.message.contains(case["error"].as_str().unwrap()), "{name}: {}", error.message);
            assert!(package.selected().is_none(), "{name}");
        }
        for _ in 0..100_000 {
            if package.empty() { break; }
            assert!(!source.empty(), "{name}");
            package.close_demands(grant.maximum_copy_bytes).unwrap();
            session.caller.retirement_turn_with_decoder(grant, &mut session.decoder, |cx| package.close(&source, cx)).unwrap();
        }
        assert!(package.empty(), "{name}");
        for _ in 0..4096 {
            if source.empty() { break; }
            session.caller.retirement_turn_with_decoder(grant, &mut session.decoder, |cx| source.close(cx)).unwrap();
        }
        assert!(source.empty(), "{name}");
        session.finish();
    }
}

#[test]
fn selected_glb_layout_reconstructs_opaque_count() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../🪟️glb-layout/root-layout-fixture.json")).unwrap();
    for case in law["cases"].as_array().unwrap().iter().filter(|case| case["opaqueCount"].is_u64()) {
        let bytes = case["bytes"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
        let mut session = Session::new(Operation::new(OperationId(103), RevisionId(1), Generation(1), 5));
        session.caller.bind_source_epoch(7);
        session.caller.retain_dispatch().unwrap();
        let grant = original_grant();
        let mut original = Some(vec![("scene.glb".to_owned(), bytes)]);
        let mut source = StableSource::default();
        for _ in 0..1024 {
            if source.ready() { break; }
            session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| source.admit(&mut original, cx)).unwrap();
        }
        assert!(source.ready());
        let mut package = SourceArchiveSet::default();
        let selected = (0..100_000).find_map(|_| session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| package.select(&source, cx)).unwrap());
        assert!(selected.is_some());
        let (archive, ordinal) = package.selected().unwrap();
        let expected = case["opaqueCount"].as_u64().unwrap() as usize;
        let layout = (0..100_000).find_map(|_| session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| archive.glb_layout(&source, ordinal, cx)).unwrap()).unwrap();
        assert_eq!(layout.opaque_count, expected);
        let again = (0..100_000).find_map(|_| session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| archive.glb_layout(&source, ordinal, cx)).unwrap()).unwrap();
        assert_eq!(again.opaque_count, expected);
        for _ in 0..100_000 {
            if package.empty() { break; }
            session.caller.retirement_turn_with_decoder(grant, &mut session.decoder, |cx| package.close(&source, cx)).unwrap();
        }
        assert!(package.empty());
        for _ in 0..4096 {
            if source.empty() { break; }
            session.caller.retirement_turn_with_decoder(grant, &mut session.decoder, |cx| source.close(cx)).unwrap();
        }
        assert!(source.empty());
        session.finish();
    }
}
