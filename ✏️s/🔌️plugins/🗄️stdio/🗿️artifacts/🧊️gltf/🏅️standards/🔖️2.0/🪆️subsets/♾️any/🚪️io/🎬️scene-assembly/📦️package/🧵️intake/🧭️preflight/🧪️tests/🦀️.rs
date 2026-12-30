//! 🧪️ Real original Source turns retain the exact archive through preflight and close.
use super::*;
use semio_framework_job::{Generation, Operation, OperationId, RevisionId};
use semio_s_artifact_stdio_contract::testing::{original_grant, registered_job::Session};

fn source_session(epoch: u64) -> Session {
    let mut session = Session::new(Operation::new(OperationId(103), RevisionId(1), Generation(1), 5));
    session.caller.bind_source_epoch(epoch);
    session.caller.retain_dispatch().unwrap();
    session
}

fn admit_source(session: &mut Session, archive: &[u8]) -> StableSource<Files> {
    let mut original = Some(vec![("model.zip".to_owned(), archive.to_vec()), ("other.zip".to_owned(), archive.to_vec())]);
    let mut source = StableSource::default();
    for _ in 0..1024 {
        if source.ready() { break; }
        session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| source.admit(&mut original, cx)).unwrap();
    }
    assert!(source.ready() && original.is_none()); source
}

fn close_all(session: &mut Session, preflight: &mut SourcePreflight, source: &mut StableSource<Files>, ordinal: usize) {
    for _ in 0..4096 {
        if preflight.empty() { break; }
        session.caller.retirement_turn_with_decoder(original_grant(), &mut session.decoder, |cx| preflight.close(source, ordinal, cx)).unwrap();
    }
    assert!(preflight.empty());
    for _ in 0..4096 {
        if source.empty() { break; }
        session.caller.retirement_turn_with_decoder(original_grant(), &mut session.decoder, |cx| source.close(cx)).unwrap();
    }
    assert!(source.empty());
}

#[test]
fn original_archive_preflight_settles_validates_identity_and_closes() {
    let law: serde_json::Value = serde_json::from_str(include_str!("cases.json")).unwrap();
    let archives: serde_json::Value = serde_json::from_str(include_str!("../../../🧷️verified-member/🧪️tests/cases.json")).unwrap();
    for name in law["selectedNames"].as_array().unwrap() {
        let row = archives["cases"].as_array().unwrap().iter().find(|row| row["name"].as_str() == name.as_str()).unwrap();
        let archive: Vec<u8> = row["archive"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
        let epoch = law["epoch"].as_u64().unwrap(); let ordinal = law["ordinal"].as_u64().unwrap() as usize;
        let mut session = source_session(epoch); let mut source = admit_source(&mut session, &archive);
        let mut foreign = admit_source(&mut session, &archive); let mut preflight = SourcePreflight::default();
        let partial = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: std::mem::size_of::<Option<Capture>>(), ..original_grant() };
        assert!(!session.caller.turn_with_decoder(partial, &mut session.decoder, |cx| preflight.admit(&source, ordinal, 0, 0, cx)).unwrap());
        assert!(preflight.capture.is_some() && preflight.cursor.is_none());
        assert!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| preflight.admit(&foreign, ordinal, 0, 0, cx)).is_err());
        assert!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| preflight.admit(&source, 1, 0, 0, cx)).is_err());
        for _ in 0..1024 {
            if session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| preflight.admit(&source, ordinal, 0, 0, cx)).unwrap() { break; }
        }
        assert!(preflight.cursor.is_some() && preflight.admission.terminal_is_empty());
        let before = preflight.cursor.as_ref().unwrap().intake.stage();
        session.caller.turn_with_decoder(Default::default(), &mut session.decoder, |cx| { assert!(!preflight.advance(&source, ordinal, cx)?); Ok(()) }).unwrap();
        assert_eq!(preflight.cursor.as_ref().unwrap().intake.stage(), before);
        assert!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| preflight.advance(&foreign, ordinal, cx)).is_err());
        let other = law["otherOrdinal"].as_u64().unwrap() as usize;
        assert!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| preflight.advance(&source, other, cx)).is_err());
        session.caller.bind_source_epoch(epoch - 1);
        assert!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| preflight.advance(&source, ordinal, cx)).is_err());
        session.caller.bind_source_epoch(law["nextEpoch"].as_u64().unwrap());
        let mut ready = false;
        for _ in 0..100_000 {
            ready = session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| preflight.advance(&source, ordinal, cx)).unwrap();
            if ready { break; }
        }
        assert!(ready);
        let total = session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| Ok(preflight.total(&source, ordinal, cx)?)).unwrap();
        assert_eq!(total, Some((law["files"].as_u64().unwrap() as usize, law["rawBytes"].as_u64().unwrap() as usize)));
        let next = law["nextEpoch"].as_u64().unwrap();
        session.caller.bind_source_epoch(next + 1);
        let before_refresh = session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| Ok(preflight.total(&source, ordinal, cx)?)).unwrap();
        assert!(before_refresh.is_none());
        assert!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| preflight.advance(&source, ordinal, cx)).unwrap());
        session.caller.bind_source_epoch(next);
        assert!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| Ok(preflight.total(&source, ordinal, cx)?)).is_err());
        session.caller.bind_source_epoch(next + 1);
        assert!(!session.caller.turn_with_decoder(Default::default(), &mut session.decoder, |cx| preflight.advance_candidate(&source, ordinal, cx)).unwrap());
        assert_eq!(preflight.cursor.as_ref().unwrap().intake.stage(), PackageIntakeStage::Restart);
        assert!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| preflight.advance_candidate(&foreign, ordinal, cx)).is_err());
        let mut candidate = false; let mut denied = false;
        for _ in 0..100_000 {
            if !denied && preflight.cursor.as_ref().unwrap().intake.stage() == PackageIntakeStage::Path {
                let grant = semio_framework_value::RetainedCloneGrant { maximum_capacity_bytes: 0, ..original_grant() };
                assert!(!session.caller.turn_with_decoder(grant, &mut session.decoder, |cx| preflight.advance_candidate(&source, ordinal, cx)).unwrap());
                assert_eq!(preflight.cursor.as_ref().unwrap().path.capacity(), 0);
                denied = true;
            }
            candidate = session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| preflight.advance_candidate(&source, ordinal, cx)).unwrap();
            if candidate { break; }
        }
        assert!(candidate && denied);
        let cursor = preflight.cursor.as_ref().unwrap();
        assert_eq!(cursor.intake.stage(), PackageIntakeStage::AwaitAdmission);
        assert_eq!(&cursor.path[..cursor.intake.path_len().unwrap()], law["candidate"].as_str().unwrap().as_bytes());
        assert_eq!(cursor.intake.member_raw_bytes(), law["rawBytes"].as_u64().unwrap() as usize);
        close_all(&mut session, &mut preflight, &mut source, ordinal);
        for _ in 0..4096 {
            if foreign.empty() { break; }
            session.caller.retirement_turn_with_decoder(original_grant(), &mut session.decoder, |cx| foreign.close(cx)).unwrap();
        }
        assert!(foreign.empty()); session.finish();
    }
}

#[test]
fn cancelled_original_archive_preflight_retires_without_a_result() {
    let law: serde_json::Value = serde_json::from_str(include_str!("cases.json")).unwrap();
    let archives: serde_json::Value = serde_json::from_str(include_str!("../../../🧷️verified-member/🧪️tests/cases.json")).unwrap();
    let archive: Vec<u8> = archives["cases"][0]["archive"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let ordinal = law["ordinal"].as_u64().unwrap() as usize; let mut session = source_session(law["epoch"].as_u64().unwrap());
    let mut source = admit_source(&mut session, &archive); let mut preflight = SourcePreflight::default();
    for _ in 0..1024 {
        if session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| preflight.admit(&source, ordinal, 0, 0, cx)).unwrap() { break; }
    }
    assert!(preflight.cursor.is_some() && preflight.admission.terminal_is_empty());
    for _ in 0..law["cancelAfter"].as_u64().unwrap() {
        assert!(!session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| preflight.advance(&source, ordinal, cx)).unwrap());
    }
    assert_eq!(preflight.cursor.as_ref().unwrap().intake.stage(), PackageIntakeStage::Preflight);
    session.caller.cancel().cancel_now();
    assert!(!session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| preflight.advance(&source, ordinal, cx)).unwrap());
    let total = session.caller.retirement_turn_with_decoder(original_grant(), &mut session.decoder, |cx| Ok(preflight.total(&source, ordinal, cx)?)).unwrap();
    assert!(total.is_none());
    close_all(&mut session, &mut preflight, &mut source, ordinal); session.finish();
}

#[test]
fn archive_envelope_respects_prior_package_byte_custody() {
    let law: serde_json::Value = serde_json::from_str(include_str!("cases.json")).unwrap();
    let archives: serde_json::Value = serde_json::from_str(include_str!("../../../🧷️verified-member/🧪️tests/cases.json")).unwrap();
    let archive: Vec<u8> = archives["cases"][0]["archive"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let ordinal = law["ordinal"].as_u64().unwrap() as usize; let mut session = source_session(law["epoch"].as_u64().unwrap());
    let mut source = admit_source(&mut session, &archive); let mut preflight = SourcePreflight::default();
    let prior = (1usize << 30) - law["remainingTooSmall"].as_u64().unwrap() as usize;
    for _ in 0..1024 {
        if session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| preflight.admit(&source, ordinal, prior, 0, cx)).unwrap() { break; }
    }
    assert!(preflight.cursor.is_some() && preflight.admission.terminal_is_empty());
    assert!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| preflight.admit(&source, ordinal, 0, 0, cx)).is_err());
    let mut refused = false;
    for _ in 0..100_000 {
        match session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| preflight.advance(&source, ordinal, cx)) {
            Ok(false) => (),
            Ok(true) => panic!("over-budget archive was admitted"),
            Err(_) => { refused = true; break; },
        }
    }
    assert!(refused);
    let total = session.caller.retirement_turn_with_decoder(original_grant(), &mut session.decoder, |cx| Ok(preflight.total(&source, ordinal, cx)?)).unwrap();
    assert!(total.is_none());
    close_all(&mut session, &mut preflight, &mut source, ordinal); session.finish();
}

#[test]
fn cancelled_candidate_releases_paid_path_before_original_source() {
    let law: serde_json::Value = serde_json::from_str(include_str!("cases.json")).unwrap();
    let archives: serde_json::Value = serde_json::from_str(include_str!("../../../🧷️verified-member/🧪️tests/cases.json")).unwrap();
    let archive: Vec<u8> = archives["cases"][0]["archive"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let ordinal = law["ordinal"].as_u64().unwrap() as usize; let mut session = source_session(law["epoch"].as_u64().unwrap());
    let mut source = admit_source(&mut session, &archive); let mut preflight = SourcePreflight::default();
    for _ in 0..1024 {
        if session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| preflight.admit(&source, ordinal, 0, 0, cx)).unwrap() { break; }
    }
    for _ in 0..100_000 {
        if session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| preflight.advance(&source, ordinal, cx)).unwrap() { break; }
    }
    assert!(preflight.confirmed());
    for _ in 0..100_000 {
        session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| preflight.advance_candidate(&source, ordinal, cx)).unwrap();
        if preflight.cursor.as_ref().unwrap().path.capacity() != 0 { break; }
    }
    assert!(preflight.cursor.as_ref().unwrap().path.capacity() >= u16::MAX as usize);
    session.caller.cancel().cancel_now();
    assert!(!session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| preflight.advance_candidate(&source, ordinal, cx)).unwrap());
    close_all(&mut session, &mut preflight, &mut source, ordinal); session.finish();
}

fn collection_effect<F>(session: &mut Session, f: F) -> bool
where F: FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
    session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| {
        let loan = cx.retained_grant();
        let Some((result, work)) = cx.with_original_source_effect(loan, |_, effect| f(effect))? else { return Ok(false); };
        let Some(progress) = result? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome::<_, ValueError> { result: Ok(RetainedCloneStep::Progress(progress)), work })?;
        Ok(true)
    }).unwrap()
}

fn actual_collection_moves_into_same_source_package_and_retires(duplicate: bool, corrupt: bool, case_name: &str, cancel_partial: bool, cancel_handoff: bool) {
    let law: serde_json::Value = serde_json::from_str(include_str!("cases.json")).unwrap();
    let archives: serde_json::Value = serde_json::from_str(include_str!("../../../🧷️verified-member/🧪️tests/cases.json")).unwrap();
    let row = archives["cases"].as_array().unwrap().iter().find(|row| row["name"].as_str() == Some(case_name)).unwrap();
    let mut archive: Vec<u8> = row["archive"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    if corrupt { archive[law["localSignatureCorruptionOffset"].as_u64().unwrap() as usize] ^= 1; }
    let ordinal = law["ordinal"].as_u64().unwrap() as usize; let mut session = source_session(law["epoch"].as_u64().unwrap());
    let mut source = admit_source(&mut session, &archive); let mut foreign = admit_source(&mut session, &archive);
    let mut collection = super::super::PackageCollection::default(); let key = law[if duplicate { "candidate" } else { "priorName" }].as_str().unwrap().as_bytes();
    assert!(collection_effect(&mut session, |effect| collection.begin_path(key, effect).map_err(|_| invalid("prior index begin failed"))));
    for _ in 0..100_000 { if collection.path_done() { break; } collection_effect(&mut session, |effect| collection.advance_path(key, effect).map(Some).map_err(|_| invalid("prior index advance failed"))); }
    assert!(collection.path_done());
    assert!(collection_effect(&mut session, |effect| collection.finish_path(effect).map(|p| p.map(|(progress, found)| { assert!(found.is_none()); progress })).map_err(|_| invalid("prior index finish failed"))));
    assert!(collection_effect(&mut session, |effect| collection.begin_member(0, effect).map_err(|_| invalid("prior ledger reserve failed"))));
    let mut member = super::super::PackageMemberBytes::new(0).unwrap(); let mut body = None;
    assert!(collection_effect(&mut session, |effect| member.handoff(&mut body, effect)));
    for _ in 0..100_000 { if collection.member_slot_demand().unwrap().is_none() { break; } collection_effect(&mut session, |effect| collection.reserve_member_slot(effect).map(Some).map_err(|_| invalid("prior slot reserve failed"))); }
    assert!(collection_effect(&mut session, |effect| collection.adopt_verified_member(&mut body, effect).map_err(|_| invalid("prior body adoption failed"))));
    assert!(collection_effect(&mut session, |effect| collection.commit_member(effect).map_err(|_| invalid("prior ledger commit failed"))));
    assert_eq!((collection.files(), collection.bytes()), (1, law["priorBytes"].as_u64().unwrap() as usize));
    let mut original = Some(collection); let mut package = SourcePackage::default();
    session.caller.turn_with_decoder(Default::default(), &mut session.decoder, |cx| { assert!(!package.admit(&source, ordinal, &mut original, cx)?); Ok(()) }).unwrap();
    assert!(original.is_some());
    for _ in 0..1024 { if session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.admit(&source, ordinal, &mut original, cx)).unwrap() { break; } }
    assert!(original.is_none());
    assert!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.preflight(&foreign, ordinal, cx)).is_err());
    for _ in 0..100_000 { if session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.preflight(&source, ordinal, cx)).unwrap() { break; } }
    assert!(package.envelope.confirmed());
    assert_eq!(package.envelope.capture.unwrap().accepted_files, 1);
    assert_eq!(package.envelope.capture.unwrap().accepted_bytes, 0);
    let mut admitted = false; let mut refused = false; let mut committed = false;
    for _ in 0..100_000 {
        match session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.candidate(&source, ordinal, cx)) {
            Ok(true) => { admitted = true; break; },
            Ok(false) => (),
            Err(_) => { refused = true; break; },
        }
    }
    let cursor = package.envelope.cursor.as_ref().unwrap();
    if duplicate {
        assert!(refused && !admitted);
        assert_eq!(cursor.intake.stage(), PackageIntakeStage::Fault);
        assert!(cursor.intake.local.is_none());
    } else {
        assert!(admitted && !refused);
        assert_eq!(cursor.intake.stage(), PackageIntakeStage::Local);
        let mut reached = false; let mut failed = false;
        for _ in 0..100_000 {
            match session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.local(&source, ordinal, cx)) {
                Ok(true) => { reached = true; break; }, Ok(false) => (), Err(_) => { failed = true; break; }
            }
        }
        if corrupt { assert!(failed && !reached); assert_eq!(package.envelope.cursor.as_ref().unwrap().intake.stage(), PackageIntakeStage::Fault); }
        else {
            assert!(reached && !failed); assert_eq!(package.envelope.cursor.as_ref().unwrap().intake.stage(), PackageIntakeStage::Decode);
            let mut verified = false; let mut rejected = false; let mut partial = false;
            for _ in 0..100_000 {
                match session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.verify_member(&source, ordinal, cx)) {
                    Ok(true) => { verified = true; break; }, Ok(false) => (), Err(_) => { rejected = true; break; }
                }
                if cancel_partial && package.member.original().is_some_and(|member| member.len() != 0) { partial = true; break; }
            }
            if cancel_partial { assert!(partial && !verified && !rejected); }
            else if case_name.ends_with("bad-crc") { assert!(rejected && !verified); }
            else {
                assert!(verified && !rejected);
                assert_eq!(package.envelope.cursor.as_ref().unwrap().intake.stage(), PackageIntakeStage::MemberReady);
                let output: Vec<u8> = package.member.original().unwrap().bytes().iter().collect();
                assert_eq!(output, row["expected"].as_str().unwrap().as_bytes());
                assert!(!session.caller.turn_with_decoder(Default::default(), &mut session.decoder, |cx| package.commit_verified(&source, ordinal, cx)).unwrap());
                for _ in 0..100_000 {
                    committed = session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.commit_verified(&source, ordinal, cx)).unwrap();
                    if committed || (cancel_handoff && package.body_issued) { break; }
                }
                if cancel_handoff { assert!(package.body_issued && !committed); }
                else {
                    assert!(committed);
                    assert!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.commit_verified(&source, ordinal, cx)).unwrap());
                    assert_eq!(package.collection.as_ref().unwrap().bytes(), law["rawBytes"].as_u64().unwrap() as usize);
                }
            }
        }
    }
    assert_eq!(package.collection.as_ref().unwrap().files(), if committed { 2 } else { 1 });
    session.caller.cancel().cancel_now();
    assert!(!session.caller.retirement_turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.commit_verified(&source, ordinal, cx)).unwrap());
    for _ in 0..100_000 { if package.empty() { break; } session.caller.retirement_turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.close(&source, ordinal, cx)).unwrap(); }
    assert!(package.empty());
    for _ in 0..4096 { if source.empty() && foreign.empty() { break; } session.caller.retirement_turn_with_decoder(original_grant(), &mut session.decoder, |cx| { if !source.empty() { source.close(cx)?; } else if !foreign.empty() { foreign.close(cx)?; } Ok(()) }).unwrap(); }
    assert!(source.empty() && foreign.empty()); session.finish();
}

#[test]
fn actual_prior_collection_admits_new_candidate_and_retires() { actual_collection_moves_into_same_source_package_and_retires(false, false, "stored", false, false); }

#[test]
fn actual_prior_collection_rejects_duplicate_before_local_header() { actual_collection_moves_into_same_source_package_and_retires(true, false, "stored", false, false); }

#[test]
fn actual_deflated_candidate_validates_local_header() { actual_collection_moves_into_same_source_package_and_retires(false, false, "deflated", false, false); }

#[test]
fn actual_candidate_rejects_invalid_local_signature() { actual_collection_moves_into_same_source_package_and_retires(false, true, "stored", false, false); }

#[test]
fn actual_stored_candidate_rejects_bad_crc() { actual_collection_moves_into_same_source_package_and_retires(false, false, "stored-bad-crc", false, false); }

#[test]
fn actual_deflated_candidate_rejects_bad_crc() { actual_collection_moves_into_same_source_package_and_retires(false, false, "deflated-bad-crc", false, false); }

#[test]
fn actual_partial_member_cancels_and_retires() { actual_collection_moves_into_same_source_package_and_retires(false, false, "stored", true, false); }

#[test]
fn actual_verified_handoff_cancels_without_ledger_commit() { actual_collection_moves_into_same_source_package_and_retires(false, false, "stored", false, true); }

#[test]
fn actual_archive_preserves_prior_index_and_quota_across_members() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("multi.json")).unwrap();
    for row in corpus["cases"].as_array().unwrap() {
        let archive: Vec<u8> = row["archive"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
        let duplicate = row["duplicate"].as_bool().unwrap(); let cancel_before_second = row["cancelBeforeSecond"].as_bool().unwrap_or(false); let mut session = source_session(7); let mut source = admit_source(&mut session, &archive);
        let mut collection = super::super::PackageCollection::default(); let key = corpus["priorName"].as_str().unwrap().as_bytes();
        assert!(collection_effect(&mut session, |effect| collection.begin_path(key, effect).map_err(|_| invalid("prior index begin failed"))));
        for _ in 0..100_000 { if collection.path_done() { break; } collection_effect(&mut session, |effect| collection.advance_path(key, effect).map(Some).map_err(|_| invalid("prior index advance failed"))); }
        assert!(collection_effect(&mut session, |effect| collection.finish_path(effect).map(|p| p.map(|(progress, found)| { assert!(found.is_none()); progress })).map_err(|_| invalid("prior index finish failed"))));
        assert!(collection_effect(&mut session, |effect| collection.begin_member(0, effect).map_err(|_| invalid("prior member reserve failed"))));
        let mut member = super::super::PackageMemberBytes::new(0).unwrap(); let mut body = None;
        assert!(collection_effect(&mut session, |effect| member.handoff(&mut body, effect)));
        for _ in 0..100_000 { if collection.member_slot_demand().unwrap().is_none() { break; } collection_effect(&mut session, |effect| collection.reserve_member_slot(effect).map(Some).map_err(|_| invalid("prior slot reserve failed"))); }
        assert!(collection_effect(&mut session, |effect| collection.adopt_verified_member(&mut body, effect).map_err(|_| invalid("prior adoption failed"))));
        assert!(collection_effect(&mut session, |effect| collection.commit_member(effect).map_err(|_| invalid("prior commit failed"))));
        let mut original = Some(collection); let mut package = SourcePackage::default();
        for _ in 0..1024 { if session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.admit(&source, 0, &mut original, cx)).unwrap() { break; } }
        for _ in 0..100_000 { if session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.preflight(&source, 0, cx)).unwrap() { break; } }
        assert!(package.envelope.confirmed());
        for _ in 0..100_000 { if session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.candidate(&source, 0, cx)).unwrap() { break; } }
        for (index, expected) in row["members"].as_array().unwrap().iter().enumerate() {
            for _ in 0..100_000 { if session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.local(&source, 0, cx)).unwrap() { break; } }
            for _ in 0..100_000 { if session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.verify_member(&source, 0, cx)).unwrap() { break; } }
            let actual: Vec<u8> = package.member.original().unwrap().bytes().iter().collect(); assert_eq!(actual, expected["content"].as_str().unwrap().as_bytes());
            for _ in 0..100_000 { if session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.commit_verified(&source, 0, cx)).unwrap() { break; } }
            assert_eq!(package.collection.as_ref().unwrap().files(), index + 2);
            let mut outcome = ArchiveContinuation::Pending; let mut refused = false;
            for _ in 0..100_000 {
                match session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.next_archive(&source, 0, cx)) {
                    Ok(ArchiveContinuation::Pending) => (), Ok(result) => { outcome = result; break; }, Err(_) => { refused = true; break; },
                }
            }
            if duplicate { assert_eq!(index, 0); assert!(refused); assert_eq!(package.collection.as_ref().unwrap().files(), 2); break; }
            assert!(!refused);
            assert_eq!(outcome, if index == 0 { ArchiveContinuation::Candidate } else { ArchiveContinuation::Complete });
            if cancel_before_second { assert_eq!(index, 0); assert_eq!(package.collection.as_ref().unwrap().files(), 2); break; }
        }
        if !duplicate && !cancel_before_second {
            assert_eq!(package.collection.as_ref().unwrap().files(), 3); assert_eq!(package.collection.as_ref().unwrap().bytes(), row["totalBytes"].as_u64().unwrap() as usize);
            let mut ready = false;
            for _ in 0..100_000 { ready = session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.handoff_snapshot(&source, 0, cx)).unwrap(); if ready { break; } }
            assert!(ready);
            {
                let snapshot = package.retirement.original_slot_mut().unwrap().as_mut().unwrap();
                let key = row["members"][0]["path"].as_str().unwrap().as_bytes().to_vec();
                let other = key.clone();
                assert!(collection_effect(&mut session, |effect| snapshot.begin_lookup(&key, effect)));
                assert!(collection_effect(&mut session, |effect| { assert!(snapshot.advance_lookup(&other, effect).is_err()); Ok(Some(RetainedCloneProgress::default())) }));
                assert!(collection_effect(&mut session, |effect| snapshot.cancel_lookup(effect)));
                assert!(collection_effect(&mut session, |effect| snapshot.begin_lookup(&key, effect)));
                for _ in 0..100_000 { if snapshot.lookup_done() { break; } collection_effect(&mut session, |effect| snapshot.advance_lookup(&key, effect).map(Some)); }
                assert!(snapshot.lookup_done());
                assert!(collection_effect(&mut session, |effect| snapshot.finish_lookup(effect).map(|result| result.map(|(progress, ordinal)| { assert_eq!(ordinal, Some(1)); progress }))));
            }
            assert!(session.caller.turn_with_decoder(Default::default(), &mut session.decoder, |cx| package.select_root(&source, 0, cx)).unwrap().is_none());
            assert!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.select_root(&source, 1, cx)).is_err());
            let root_fixture = &row["rootSelection"];
            let cancel = root_fixture["cancel"].as_bool().unwrap();
            let winner = root_fixture["winner"].as_u64().map(|value| value as usize);
            if cancel {
                for _ in 0..100_000 {
                    if package.root.has_pending_name_byte() { break; }
                    assert!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.select_root(&source, 0, cx)).unwrap().is_none());
                }
                assert!(package.root.has_pending_name_byte());
                assert!(package.retirement.original().is_none());
            }
            let mut selected = None;
            for _ in 0..100_000 {
                selected = if cancel {
                    session.caller.retirement_turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.root_turn(&source, 0, true, cx)).unwrap()
                } else {
                    session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.select_root(&source, 0, cx)).unwrap()
                };
                if selected.is_some() { break; }
            }
            assert_eq!(selected, Some(winner));
            assert_eq!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.select_root(&source, 0, cx)).unwrap(), selected);
            if let Some(member) = winner {
                let expected = row["members"][member - 1]["content"].as_str().unwrap().as_bytes();
                let range = 0..expected.len();
                assert!(!session.caller.turn_with_decoder(Default::default(), &mut session.decoder, |cx| package.begin_root_wire(&source, 0, range.clone(), cx)).unwrap());
                assert!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.begin_root_wire(&source, 1, range.clone(), cx)).is_err());
                assert!(!session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.begin_root_wire(&source, 0, range.clone(), cx)).unwrap());
                assert!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.begin_root_wire(&source, 0, range, cx)).unwrap());
                session.caller.bind_source_epoch(8);
                assert!(!session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.advance_root_wire(&source, 0, cx)).unwrap());
                session.caller.bind_source_epoch(7);
                assert!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.advance_root_wire(&source, 0, cx)).is_err());
                session.caller.bind_source_epoch(8);
                let no_capacity = semio_framework_value::RetainedCloneGrant { maximum_capacity_bytes: 0, ..original_grant() };
                for _ in 0..8 {
                    assert!(!session.caller.turn_with_decoder(no_capacity, &mut session.decoder, |cx| package.advance_root_wire(&source, 0, cx)).unwrap());
                }
                assert!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.root_wire(&source, 0, cx)).unwrap().is_none());
                let mut ready = false;
                for _ in 0..1024 {
                    ready = session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.advance_root_wire(&source, 0, cx)).unwrap();
                    if ready { break; }
                }
                assert!(ready);
                assert!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.root_wire(&source, 1, cx)).is_err());
                let wire = session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.root_wire(&source, 0, cx)).unwrap().unwrap();
                assert_eq!(wire, expected);
                let document: serde_json::Value = serde_json::from_slice(wire).unwrap();
                assert_eq!(document["asset"]["version"], "2.0");
                assert_eq!(document["buffers"][0]["uri"], row["members"][1]["path"]);
            }
            let snapshot = package.retirement.original().unwrap(); assert!(snapshot.is_usable()); assert_eq!(snapshot.member_count(), 3); assert_eq!(snapshot.total_bytes(), row["totalBytes"].as_u64().unwrap() as usize);
            let unicode = row["name"].as_str() == Some("unicode-page-split");
            assert!(session.caller.turn_with_decoder(Default::default(), &mut session.decoder, |cx| package.lend_member(&source, 0, 1, 1, cx)).unwrap().is_none());
            assert!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.lend_member(&source, 1, 1, 1, cx)).is_err());
            {
                let length = row["members"][0]["content"].as_str().unwrap().len();
                let mut peek = session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.lend_member(&source, 0, 1, length, cx)).unwrap().unwrap();
                assert!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| peek.prepare(cx)).unwrap());
                assert_eq!(session.caller.turn_with_decoder(Default::default(), &mut session.decoder, |cx| peek.peek_json(cx)).unwrap(), OriginalJsonPeek::Pending);
                assert_eq!(peek.range.position(), 0);
                let observed = session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| peek.peek_json(cx)).unwrap();
                assert_eq!(observed, OriginalJsonPeek::Byte(b'{')); assert!(observed.is_container()); assert_eq!(peek.range.position(), 0);
                assert_eq!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| peek.peek_json(cx)).unwrap(), observed);
                assert!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| peek.consume(1, cx)).unwrap());
                assert_eq!(peek.range.position(), 1);
                assert_eq!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| peek.peek_json(cx)).unwrap(), OriginalJsonPeek::Byte(b'"'));
                assert!(session.caller.retirement_turn_with_decoder(original_grant(), &mut session.decoder, |cx| peek.close(cx)).unwrap());
            }
            if unicode {
                assert!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.lend_member(&source, 1, 1, 1, cx)).is_err());
                let mut invalid_range = session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.lend_member(&source, 0, 1, row["members"][0]["content"].as_str().unwrap().len() + 1, cx)).unwrap().unwrap();
                assert!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| invalid_range.prepare(cx)).is_err());
                assert!(session.caller.retirement_turn_with_decoder(original_grant(), &mut session.decoder, |cx| invalid_range.close(cx)).unwrap());
            }
            for (index, expected) in row["members"].as_array().unwrap().iter().enumerate() {
                assert!(collection_effect(&mut session, |effect| {
                    let Some((progress, member)) = snapshot.member(index + 1, effect)? else { return Ok(None); };
                    let actual: Vec<u8> = member.iter().collect(); assert_eq!(actual, expected["content"].as_str().unwrap().as_bytes()); Ok(Some(progress))
                }));
                let expected_bytes = expected["content"].as_str().unwrap().as_bytes();
                let mut reader = session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.lend_member(&source, 0, index + 1, expected_bytes.len(), cx)).unwrap().unwrap();
                assert!(!session.caller.turn_with_decoder(Default::default(), &mut session.decoder, |cx| reader.prepare(cx)).unwrap());
                if unicode && index == 0 { session.caller.bind_source_epoch(8); }
                assert!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| reader.prepare(cx)).unwrap());
                if unicode && index == 0 {
                    session.caller.bind_source_epoch(7);
                    assert!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| reader.next_span(cx)).is_err());
                    session.caller.bind_source_epoch(8);
                }
                let mut streamed = Vec::new(); let mut span_ends = Vec::new();
                for _ in 0..100_000 {
                    if reader.is_done() { break; }
                    let span = session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| reader.next_span(cx)).unwrap().unwrap();
                    let offered = span.len(); streamed.extend_from_slice(span); span_ends.push(streamed.len());
                    assert!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| reader.consume(offered, cx)).unwrap());
                }
                assert!(reader.is_done()); assert_eq!(streamed, expected_bytes);
                if unicode && index == 0 {
                    let utf8 = row["unicodeOffset"].as_u64().unwrap() as usize; let escape = row["escapeOffset"].as_u64().unwrap() as usize;
                    assert!(span_ends.contains(&(utf8 + 1)) && span_ends.contains(&(escape + 1)));
                    assert_eq!(&streamed[utf8..utf8 + 2], "é".as_bytes()); assert_eq!(&streamed[escape..escape + 2], b"\\u");
                }
                assert!(session.caller.retirement_turn_with_decoder(original_grant(), &mut session.decoder, |cx| reader.close(cx)).unwrap());
            }
            let imported = super::super::super::import_package(vec![("model.zip".to_owned(), archive.clone())]).unwrap();
            assert_eq!(imported.document.asset.version, "2.0"); assert!(imported.document.buffers[0].uri.is_none());
            assert_eq!(imported.buffers[0], row["members"][1]["content"].as_str().unwrap().as_bytes());
            let length = row["members"][0]["content"].as_str().unwrap().len();
            let mut reader = session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.lend_member(&source, 0, 1, length, cx)).unwrap().unwrap();
            assert!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| reader.prepare(cx)).unwrap());
            session.caller.cancel().cancel_now();
            assert!(session.caller.retirement_turn_with_decoder(original_grant(), &mut session.decoder, |cx| reader.next_span(cx)).unwrap().is_none());
            assert!(session.caller.retirement_turn_with_decoder(original_grant(), &mut session.decoder, |cx| reader.close(cx)).unwrap());
        } else { assert!(package.retirement.original().is_none()); }
        session.caller.cancel().cancel_now();
        for _ in 0..100_000 { if package.empty() { break; } session.caller.retirement_turn_with_decoder(original_grant(), &mut session.decoder, |cx| package.close(&source, 0, cx)).unwrap(); }
        assert!(package.empty());
        for _ in 0..4096 { if source.empty() { break; } session.caller.retirement_turn_with_decoder(original_grant(), &mut session.decoder, |cx| source.close(cx)).unwrap(); }
        assert!(source.empty()); session.finish();
    }
}
