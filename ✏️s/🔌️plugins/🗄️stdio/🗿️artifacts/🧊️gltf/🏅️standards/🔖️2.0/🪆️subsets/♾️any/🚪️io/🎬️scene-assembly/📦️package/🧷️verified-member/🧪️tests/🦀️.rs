//! 🧪️ One canonical member remains private through integrity validation.
use super::*;
use semio_framework_value::{effect_fixture, RetainedCloneGrant};
use semio_framework_value::retirement::controlled::ControlledRetirement;

#[test]
fn canonical_archive_stages_only_its_verified_member_output() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("cases.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    for case in fixture["cases"].as_array().unwrap() {
        let source: Vec<u8> = case["archive"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
        let mut operation = VerifiedArchiveMember::new(&source).unwrap(); let mut failed = false;
        let before = operation.stage();
        let denied = effect_fixture::with_effect(RetainedCloneGrant::default(), 1 << 20, &mut None, |effect| operation.read_step(effect)).unwrap();
        assert_eq!(denied, Default::default()); assert_eq!(operation.stage(), before);
        for _ in 0..500_000 {
            match operation.stage() {
                PackageIntakeStage::Preflight | PackageIntakeStage::Directory | PackageIntakeStage::Path => { effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.read_step(effect)).unwrap(); }
                PackageIntakeStage::Restart => { effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.restart(effect)).unwrap(); }
                PackageIntakeStage::AwaitAdmission => {
                    if !operation.indexed {
                        effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.begin_candidate(effect)).unwrap().unwrap();
                        for _ in 0..100_000 { if operation.candidate_done() { break; } effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.advance_candidate(effect)).unwrap(); }
                        assert!(operation.candidate_done()); effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.finish_candidate(effect)).unwrap().unwrap();
                    }
                    if !operation.reserved { effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.reserve_member(effect)).unwrap().unwrap(); }
                    effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.admit_candidate(effect)).unwrap();
                }
                PackageIntakeStage::Local => { effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.local_step(effect)).unwrap(); }
                PackageIntakeStage::DecoderAdmission => { effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.admit_decoder(effect)).unwrap(); }
                PackageIntakeStage::Decode => {
                    if operation.member.is_none() { effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.prepare_output(effect)).unwrap().unwrap(); }
                    if operation.intake.history_funding_demand().is_some() { effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.reserve_history(effect)).unwrap(); }
                    if operation.filled != operation.flushed {
                        if operation.member.as_ref().unwrap().bytes().reserved_byte_slots() == 0 { effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.reserve_output(effect)).unwrap(); }
                        effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.flush_output(effect)).unwrap();
                    } else if effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.decode(effect)).is_err() { failed = true; break; }
                }
                PackageIntakeStage::CloseEntry => {
                    if operation.filled != operation.flushed {
                        if operation.member.as_ref().unwrap().bytes().reserved_byte_slots() == 0 { effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.reserve_output(effect)).unwrap(); }
                        effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.flush_output(effect)).unwrap();
                    } else { effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.close_step(effect)).unwrap(); }
                }
                PackageIntakeStage::MemberReady => break,
                other => panic!("unexpected stage {other:?}"),
            }
        }
        if case["outcome"] == "ready" {
            assert_eq!(operation.stage(), PackageIntakeStage::MemberReady); assert!(!failed);
            assert_eq!(operation.member.as_ref().unwrap().bytes().iter().collect::<Vec<_>>(), case["expected"].as_str().unwrap().as_bytes());
            assert!(effect_fixture::with_effect(RetainedCloneGrant::default(), 1 << 20, &mut None, |effect| operation.handoff_verified_body(effect)).unwrap().is_none());
            effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.handoff_verified_body(effect)).unwrap().unwrap();
            assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.handoff_verified_body(effect)).is_err());
            while operation.collection.member_slot_demand().unwrap().is_some() { effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.reserve_collection_slot(effect)).unwrap(); }
            assert!(effect_fixture::with_effect(RetainedCloneGrant::default(), 1 << 20, &mut None, |effect| operation.adopt_verified(effect)).unwrap().is_none()); assert!(operation.staged.is_some());
            effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.adopt_verified(effect)).unwrap().unwrap();
            assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.adopt_verified(effect)).is_err());
            effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.commit_verified(effect)).unwrap().unwrap();
            effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.acknowledge(effect)).unwrap();
            effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.begin_close(false, effect)).unwrap().unwrap();
            for _ in 0..100 { if operation.intake.terminal_is_empty() { break; } effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.close_step(effect)).unwrap(); }
            assert!(operation.intake.terminal_is_empty()); let mut output = None;
            assert!(effect_fixture::with_effect(RetainedCloneGrant::default(), 1 << 20, &mut None, |effect| operation.handoff_snapshot(&mut output, effect)).unwrap().is_none());
            effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.handoff_snapshot(&mut output, effect)).unwrap().unwrap();
            let mut other = None; assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.handoff_snapshot(&mut other, effect)).is_err());
            let snapshot = output.unwrap(); let (_, bytes) = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| snapshot.member(0, effect)).unwrap().unwrap();
            assert_eq!(bytes.iter().collect::<Vec<_>>(), case["expected"].as_str().unwrap().as_bytes());
            let mut close = ControlledRetirement::new(snapshot).map_err(|(error, _)| error).unwrap();
            for _ in 0..100_000 { if close.terminal_is_empty() { break; } let turn = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| close.step(4096, effect)); effect_fixture::settled(turn).result.unwrap(); }
            assert!(close.terminal_is_empty());
        } else {
            assert!(failed); assert_eq!(operation.stage(), PackageIntakeStage::Fault);
            assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.handoff_verified_body(effect)).is_err());
            effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.begin_close(true, effect)).unwrap().unwrap();
            for _ in 0..100 { if operation.intake.terminal_is_empty() { break; } effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.close_step(effect)).unwrap(); }
            assert!(operation.intake.terminal_is_empty()); let mut output = None;
            effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.handoff_cancelled(&mut output, effect)).unwrap().unwrap();
            let mut other = None; assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.handoff_cancelled(&mut other, effect)).is_err());
            let mut close = ControlledRetirement::new(output.unwrap()).map_err(|(error, _)| error).unwrap();
            for _ in 0..100_000 { if close.terminal_is_empty() { break; } let turn = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| close.step(4096, effect)); effect_fixture::settled(turn).result.unwrap(); }
            assert!(close.terminal_is_empty());
        }
    }
}

#[test]
fn cancelling_before_read_returns_only_opaque_retirement_custody() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("cases.json")).unwrap();
    let source: Vec<u8> = fixture["cases"][0]["archive"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let grant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    let mut operation = VerifiedArchiveMember::new(&source).unwrap();
    assert!(effect_fixture::with_effect(RetainedCloneGrant::default(), 1 << 20, &mut None, |effect| operation.begin_close(true, effect)).unwrap().is_none());
    effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.begin_close(true, effect)).unwrap().unwrap();
    assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.reserve_output(effect)).is_err());
    for _ in 0..100 { if operation.intake.terminal_is_empty() { break; } effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.close_step(effect)).unwrap(); }
    let mut partial = None; assert!(effect_fixture::with_effect(RetainedCloneGrant::default(), 1 << 20, &mut None, |effect| operation.handoff_cancelled(&mut partial, effect)).unwrap().is_none());
    effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.handoff_cancelled(&mut partial, effect)).unwrap().unwrap();
    let mut close = ControlledRetirement::new(partial.unwrap()).map_err(|(error, _)| error).unwrap();
    for _ in 0..100_000 { if close.terminal_is_empty() { break; } let turn = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| close.step(4096, effect)); effect_fixture::settled(turn).result.unwrap(); }
    assert!(close.terminal_is_empty());
}

#[test]
fn cancelling_with_unverified_decoder_output_never_yields_a_snapshot() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("cases.json")).unwrap();
    let source: Vec<u8> = fixture["cases"][0]["archive"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let grant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    let mut operation = VerifiedArchiveMember::new(&source).unwrap();
    for _ in 0..500_000 {
        match operation.stage() {
            PackageIntakeStage::Preflight | PackageIntakeStage::Directory | PackageIntakeStage::Path => { effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.read_step(effect)).unwrap(); }
            PackageIntakeStage::Restart => { effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.restart(effect)).unwrap(); }
            PackageIntakeStage::AwaitAdmission => {
                effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.begin_candidate(effect)).unwrap().unwrap();
                for _ in 0..100_000 { if operation.candidate_done() { break; } effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.advance_candidate(effect)).unwrap(); }
                effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.finish_candidate(effect)).unwrap().unwrap();
                effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.reserve_member(effect)).unwrap().unwrap();
                effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.admit_candidate(effect)).unwrap();
            }
            PackageIntakeStage::Local => { effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.local_step(effect)).unwrap(); }
            PackageIntakeStage::DecoderAdmission => { effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.admit_decoder(effect)).unwrap(); }
            PackageIntakeStage::Decode => { effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.prepare_output(effect)).unwrap().unwrap(); effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.decode(effect)).unwrap(); break; }
            other => panic!("unexpected stage {other:?}"),
        }
    }
    assert!(operation.filled > 0); assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.handoff_verified_body(effect)).is_err());
    effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.begin_close(true, effect)).unwrap().unwrap();
    assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.flush_output(effect)).is_err());
    for _ in 0..100 { if operation.intake.terminal_is_empty() { break; } effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.close_step(effect)).unwrap(); }
    let mut snapshot = None; assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.handoff_snapshot(&mut snapshot, effect)).is_err());
    let mut partial = None; effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| operation.handoff_cancelled(&mut partial, effect)).unwrap().unwrap();
    let mut close = ControlledRetirement::new(partial.unwrap()).map_err(|(error, _)| error).unwrap();
    for _ in 0..100_000 { if close.terminal_is_empty() { break; } let turn = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| close.step(4096, effect)); effect_fixture::settled(turn).result.unwrap(); }
    assert!(close.terminal_is_empty());
}

#[test]
fn original_job_constructs_owned_archive_and_returns_its_backing() {
    use semio_framework_job::{admit_original_construction_settled, Generation, Operation, OperationId, OriginalConstructionAdmission, OriginalConstructionDemand, RevisionId};
    use semio_s_artifact_stdio_contract::testing::{original_grant, registered_job::Session};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("cases.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap().iter().filter(|case| case["outcome"] == "ready") {
        let values = case["archive"].as_array().unwrap();
        let mut bytes = Vec::with_capacity(values.len() + 64);
        bytes.extend(values.iter().map(|value| value.as_u64().unwrap() as u8));
        let pointer = bytes.as_ptr(); let capacity = bytes.capacity(); let length = bytes.len();
        let mut source = Some(bytes); let mut actor = None; let mut admission = OriginalConstructionAdmission::default();
        let quote = VerifiedArchiveMember::owned_admission_demand();
        let demand = OriginalConstructionDemand { items: 1, copy_bytes: quote.copy_bytes, capacity_bytes: quote.capacity_bytes, release_bytes: quote.release_bytes, depth: quote.depth };
        let mut session = Session::new(Operation::new(OperationId(91), RevisionId(1), Generation(1), 5));
        let mut calls = 0;
        let denied = session.caller.turn_with_decoder(RetainedCloneGrant::default(), &mut session.decoder, |cx| {
            admit_original_construction_settled(cx, &mut admission, &mut actor, demand, VerifiedArchiveMember::owned_admission_work_demand(), |scope, _| { calls += 1; VerifiedArchiveMember::construct_owned(&mut source, scope) })
        }).unwrap();
        assert!(!denied); assert_eq!(calls, 0); assert!(actor.is_none()); assert_eq!(source.as_ref().unwrap().as_ptr(), pointer);
        let mut settled = false;
        for _ in 0..128 {
            settled = session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| {
                admit_original_construction_settled(cx, &mut admission, &mut actor, demand, VerifiedArchiveMember::owned_admission_work_demand(), |scope, _| { calls += 1; VerifiedArchiveMember::construct_owned(&mut source, scope) })
            }).unwrap();
            if settled { break; }
        }
        assert!(settled); assert_eq!(calls, 1); assert!(source.is_none()); assert!(admission.terminal_is_empty());
        let mut actor = actor.unwrap();
        match &actor.source { ArchiveSource::Owned(bytes) => { assert_eq!(bytes.as_ptr(), pointer); assert_eq!(bytes.capacity(), capacity); assert_eq!(bytes.len(), length); }, _ => panic!("archive ownership changed") }
        let grant = original_grant();
        effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| actor.begin_close(true, effect)).unwrap().unwrap();
        for _ in 0..128 { if actor.intake.terminal_is_empty() { break; } effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| actor.close_step(effect)).unwrap(); }
        assert!(actor.intake.terminal_is_empty());
        let mut cancelled = None;
        effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| actor.handoff_cancelled(&mut cancelled, effect)).unwrap().unwrap();
        let mut returned = None;
        effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| actor.handoff_owned_source(&mut returned, effect)).unwrap().unwrap();
        let bytes = returned.unwrap(); assert_eq!(bytes.as_ptr(), pointer); assert_eq!(bytes.capacity(), capacity); assert_eq!(bytes.len(), length);
        let mut close = ControlledRetirement::new((bytes, cancelled.unwrap())).map_err(|(error, _)| error).unwrap();
        for _ in 0..100_000 { if close.terminal_is_empty() { break; } let turn = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| close.step(4096, effect)); effect_fixture::settled(turn).result.unwrap(); }
        assert!(close.terminal_is_empty()); drop(actor); session.finish();
    }
}

#[test]
fn host_driver_quotes_each_action_and_returns_only_verified_or_cancelled_custody() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("cases.json")).unwrap();
    let broad = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    for case in fixture["cases"].as_array().unwrap() {
        let source: Vec<u8> = case["archive"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
        let mut actor = VerifiedArchiveMember::new(&source).unwrap();
        let (mut snapshot, mut cancelled, mut original) = (None, None, None);
        let mut cancelling = false; let mut complete = false; let mut failed = false;
        for _ in 0..500_000 {
            let Some(plan) = actor.plan(cancelling).unwrap() else { complete = true; break; };
            let mut receivers = VerifiedMemberReceivers { snapshot: &mut snapshot, cancelled: &mut cancelled, source: &mut original };
            let denied = effect_fixture::with_effect(RetainedCloneGrant::default(), 1 << 20, &mut None, |effect| actor.step(cancelling, &mut receivers, effect)).unwrap();
            assert!(matches!(denied, VerifiedMemberStep::Denied));
            let grant = RetainedCloneGrant { maximum_items: plan.items, maximum_copy_bytes: plan.demand.copy_bytes, maximum_capacity_bytes: plan.demand.capacity_bytes, maximum_release_bytes: plan.demand.release_bytes, maximum_depth: plan.demand.depth };
            match effect_fixture::with_effect(grant, plan.work, &mut None, |effect| actor.step(cancelling, &mut receivers, effect)) {
                Ok(VerifiedMemberStep::Advanced(progress)) => assert!(progress.copied_items != 0 || progress.copied_bytes != 0 || progress.retained_capacity_bytes != 0 || progress.released_bytes != 0),
                Ok(VerifiedMemberStep::Complete) => panic!("planned action completed without a turn"),
                Ok(VerifiedMemberStep::Denied) => panic!("advertised grant did not fund its action"),
                Err(_) if !cancelling => { failed = true; cancelling = true; },
                Err(error) => panic!("cancellation failed: {error:?}"),
            }
        }
        assert!(complete); assert!(original.is_none());
        if case["outcome"] == "ready" {
            assert!(!failed); assert!(cancelled.is_none());
            let snapshot = snapshot.unwrap();
            let (_, bytes) = effect_fixture::with_effect(broad, 1 << 20, &mut None, |effect| snapshot.member(0, effect)).unwrap().unwrap();
            assert_eq!(bytes.iter().collect::<Vec<_>>(), case["expected"].as_str().unwrap().as_bytes());
            let mut close = ControlledRetirement::new(snapshot).map_err(|(error, _)| error).unwrap();
            for _ in 0..100_000 { if close.terminal_is_empty() { break; } let turn = effect_fixture::with_effect(broad, 1 << 20, &mut None, |effect| close.step(4096, effect)); effect_fixture::settled(turn).result.unwrap(); }
            assert!(close.terminal_is_empty());
        } else {
            assert!(failed); assert!(snapshot.is_none());
            let mut close = ControlledRetirement::new(cancelled.unwrap()).map_err(|(error, _)| error).unwrap();
            for _ in 0..100_000 { if close.terminal_is_empty() { break; } let turn = effect_fixture::with_effect(broad, 1 << 20, &mut None, |effect| close.step(4096, effect)); effect_fixture::settled(turn).result.unwrap(); }
            assert!(close.terminal_is_empty());
        }
    }
}

#[test]
fn host_driver_cancels_without_publishing_a_partial_member() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("cases.json")).unwrap();
    let source: Vec<u8> = fixture["cases"][0]["archive"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let grant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    let mut actor = VerifiedArchiveMember::new(&source).unwrap();
    let (mut snapshot, mut cancelled, mut original) = (None, None, None);
    for turn in 0..10_000 {
        let mut receivers = VerifiedMemberReceivers { snapshot: &mut snapshot, cancelled: &mut cancelled, source: &mut original };
        match effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| actor.step(turn >= 3, &mut receivers, effect)).unwrap() {
            VerifiedMemberStep::Complete => break,
            VerifiedMemberStep::Advanced(_) => (),
            VerifiedMemberStep::Denied => panic!("broad cancellation grant was denied"),
        }
    }
    assert!(actor.plan(true).unwrap().is_none()); assert!(snapshot.is_none()); assert!(original.is_none());
    let mut close = ControlledRetirement::new(cancelled.unwrap()).map_err(|(error, _)| error).unwrap();
    for _ in 0..100_000 { if close.terminal_is_empty() { break; } let turn = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| close.step(4096, effect)); effect_fixture::settled(turn).result.unwrap(); }
    assert!(close.terminal_is_empty());
}

#[test]
fn verified_glb_archive_lends_its_original_json_and_optional_bin() {
    use super::super::glb_layout::{PackageGlbLayout, PackageGlbPayload};
    use semio_framework_deflate::zip_archive::ZipEntryDecodeError;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("glb.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    for case in fixture["cases"].as_array().unwrap() {
        let bytes = |v: &serde_json::Value| -> Vec<u8> { v.as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u8).collect() };
        let source = bytes(&case["archive"]);
        let expected = bytes(&case["glb"]);
        let mut actor = VerifiedArchiveMember::with_canonical(&source, CanonicalMember::Glb).unwrap();
        let (mut snapshot, mut cancelled, mut original) = (None, None, None);
        let mut cancelling = false; let mut crc = false; let mut complete = false;
        for _ in 0..500_000 {
            let mut receivers = VerifiedMemberReceivers { snapshot: &mut snapshot, cancelled: &mut cancelled, source: &mut original };
            match effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| actor.step(cancelling, &mut receivers, effect)) {
                Ok(VerifiedMemberStep::Advanced(_)) => (),
                Ok(VerifiedMemberStep::Complete) => { complete = true; break; },
                Ok(VerifiedMemberStep::Denied) => panic!("broad archive grant was denied"),
                Err(VerifiedMemberError::IntakeProgress { error: PackageIntakeError::Decode(ZipEntryDecodeError::Crc), .. }) if !cancelling => { crc = true; cancelling = true; },
                Err(error) => panic!("archive refused unexpectedly: {error:?}"),
            }
        }
        assert!(complete); assert!(original.is_none()); assert_eq!(crc, case["outcome"] == "crc");
        if crc {
            assert!(snapshot.is_none());
            let mut close = ControlledRetirement::new(cancelled.unwrap()).map_err(|(error, _)| error).unwrap();
            for _ in 0..100_000 { if close.terminal_is_empty() { break; } let turn = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| close.step(4096, effect)); effect_fixture::settled(turn).result.unwrap(); }
            assert!(close.terminal_is_empty()); continue;
        }
        assert!(cancelled.is_none());
        let snapshot = snapshot.unwrap();
        let (_, member) = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| snapshot.member(0, effect)).unwrap().unwrap();
        assert_eq!(member.iter().collect::<Vec<_>>(), expected);
        let mut scanner = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| PackageGlbLayout::start(&snapshot, 0, 3, effect)).unwrap().unwrap();
        for _ in 0..10_000 {
            if scanner.result().is_some() { break; }
            effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| scanner.advance(effect)).unwrap().unwrap();
        }
        assert!(scanner.result().is_some());
        let mut layout = None;
        effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| scanner.take_layout(&mut layout, effect)).unwrap().unwrap();
        let layout = layout.unwrap();
        assert_eq!(&expected[layout.ranges().json.clone()], bytes(&case["json"]));
        assert_eq!(layout.ranges().bin.is_some(), !case["bin"].is_null());
        for (kind, expected_field) in [(PackageGlbPayload::Json, &case["json"]), (PackageGlbPayload::Bin, &case["bin"])] {
            let payload = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| layout.begin_payload(kind, 3, effect)).unwrap();
            if expected_field.is_null() { assert!(payload.is_none()); continue; }
            let mut payload = payload.unwrap();
            effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| payload.prepare(effect)).unwrap().unwrap();
            let mut collected = Vec::new();
            while !payload.is_done() {
                let (_, span) = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| payload.next_span(effect)).unwrap().unwrap();
                let count = span.len(); collected.extend_from_slice(span);
                effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| payload.consume(count, effect)).unwrap().unwrap();
            }
            assert_eq!(collected, bytes(expected_field));
            effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| payload.close(effect)).unwrap().unwrap();
        }
        drop(layout); drop(scanner);
        let mut close = ControlledRetirement::new(snapshot).map_err(|(error, _)| error).unwrap();
        for _ in 0..100_000 { if close.terminal_is_empty() { break; } let turn = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| close.step(4096, effect)); effect_fixture::settled(turn).result.unwrap(); }
        assert!(close.terminal_is_empty());
    }
}

#[test]
fn explicit_canonical_selector_refuses_the_other_member_name() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("glb.json")).unwrap();
    let source: Vec<u8> = fixture["cases"][0]["archive"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let grant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    let mut actor = VerifiedArchiveMember::with_canonical(&source, CanonicalMember::Gltf).unwrap();
    let (mut snapshot, mut cancelled, mut original) = (None, None, None);
    let mut refused = false; let mut complete = false;
    for _ in 0..100_000 {
        let mut receivers = VerifiedMemberReceivers { snapshot: &mut snapshot, cancelled: &mut cancelled, source: &mut original };
        match effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| actor.step(refused, &mut receivers, effect)) {
            Ok(VerifiedMemberStep::Advanced(_)) => (),
            Ok(VerifiedMemberStep::Complete) => { complete = true; break; },
            Ok(VerifiedMemberStep::Denied) => panic!("broad selector grant was denied"),
            Err(VerifiedMemberError::Work(_)) if !refused => refused = true,
            Err(error) => panic!("unexpected selector failure: {error:?}"),
        }
    }
    assert!(refused && complete); assert!(snapshot.is_none() && original.is_none());
    let mut close = ControlledRetirement::new(cancelled.unwrap()).map_err(|(error, _)| error).unwrap();
    for _ in 0..100_000 { if close.terminal_is_empty() { break; } let turn = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| close.step(4096, effect)); effect_fixture::settled(turn).result.unwrap(); }
    assert!(close.terminal_is_empty());
}

#[test]
fn verified_json_member_exposes_original_pages_but_no_whole_slice() {
    use super::super::range_read::PackageMemberRange;
    let case: serde_json::Value = serde_json::from_str(include_str!("json-boundary.json")).unwrap();
    let source: Vec<u8> = case["archive"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let expected = format!("{}{}{}", case["prefix"].as_str().unwrap(), "x".repeat(case["padding"].as_u64().unwrap() as usize), case["suffix"].as_str().unwrap());
    assert_eq!(expected.len(), case["length"].as_u64().unwrap() as usize);
    let grant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    let mut actor = VerifiedArchiveMember::new(&source).unwrap();
    let (mut snapshot, mut cancelled, mut original) = (None, None, None);
    let mut done = false;
    for _ in 0..500_000 {
        let mut receivers = VerifiedMemberReceivers { snapshot: &mut snapshot, cancelled: &mut cancelled, source: &mut original };
        match effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| actor.step(false, &mut receivers, effect)).unwrap() {
            VerifiedMemberStep::Advanced(_) => (),
            VerifiedMemberStep::Complete => { done = true; break; },
            VerifiedMemberStep::Denied => panic!("broad package grant was denied"),
        }
    }
    assert!(done && cancelled.is_none() && original.is_none());
    let snapshot = snapshot.unwrap();
    let (_, member) = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| snapshot.member(0, effect)).unwrap().unwrap();
    assert_eq!(member.len(), expected.len());
    let first = member.contiguous_at(0).unwrap();
    assert!(first.len() < member.len());
    let original_pointer = first.as_ptr();
    let mut range = PackageMemberRange::new(&snapshot, 0, 0..member.len(), case["spanLimit"].as_u64().unwrap() as usize).unwrap();
    assert!(effect_fixture::with_effect(RetainedCloneGrant::default(), 1 << 20, &mut None, |effect| range.prepare(effect)).unwrap().is_none());
    effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| range.prepare(effect)).unwrap().unwrap();
    let mut collected = Vec::new(); let mut spans = 0;
    while !range.is_done() {
        let (_, span) = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| range.next_span(effect)).unwrap().unwrap();
        if spans == 0 { assert_eq!(span.as_ptr(), original_pointer); }
        assert!(span.len() <= case["spanLimit"].as_u64().unwrap() as usize);
        let count = span.len(); collected.extend_from_slice(span); spans += 1;
        effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| range.consume(count, effect)).unwrap().unwrap();
    }
    assert!(spans >= 2); assert_eq!(collected, expected.as_bytes());
    effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| range.close(effect)).unwrap().unwrap();
    drop(range);
    let mut close = ControlledRetirement::new(snapshot).map_err(|(error, _)| error).unwrap();
    for _ in 0..100_000 { if close.terminal_is_empty() { break; } let turn = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| close.step(4096, effect)); effect_fixture::settled(turn).result.unwrap(); }
    assert!(close.terminal_is_empty());
}
