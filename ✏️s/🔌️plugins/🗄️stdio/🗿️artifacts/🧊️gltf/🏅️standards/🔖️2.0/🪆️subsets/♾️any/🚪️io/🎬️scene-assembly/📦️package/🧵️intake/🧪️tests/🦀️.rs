use super::*;

#[test]
fn normalized_paths_follow_the_neutral_fixture_one_byte_at_a_time() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("paths.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let source = name.as_bytes();
        let mut cursor = PackagePathCursor::new(0..source.len(), source.len()).unwrap();
        let mut scratch = vec![0u8; source.len() + 1]; let mut failure = None;
        for _ in 0..100_000 {
            let budget = PackagePathBudget { reads: 1, items: 1, copy_bytes: 1, work: 2, read_work: 0 };
            let (step, result) = cursor.advance(source, &mut scratch, budget, &mut || true);
            assert!(step.reads <= 1 && step.items <= 1 && step.copy_bytes <= 1 && step.work <= 2);
            if let Err(error) = result { failure = Some(error); break; }
            if step.done { break; }
        }
        if case["error"] == "unsafe" { assert_eq!(failure, Some(PackagePathError::Unsafe)); }
        else { assert_eq!(failure, None); assert!(cursor.is_done()); assert_eq!(std::str::from_utf8(&scratch[..cursor.path_len()]).unwrap(), case["normalized"].as_str().unwrap()); }
    }
}

#[test]
fn normalized_path_waits_for_caller_backing_without_losing_state() {
    let source: &[u8] = b"model.gltf"; let mut cursor = PackagePathCursor::new(0..source.len(), source.len()).unwrap();
    let budget = PackagePathBudget { reads: 64, items: 64, copy_bytes: 64, work: 128, read_work: 0 };
    let mut empty = [];
    let (turn, result) = cursor.advance(source, &mut empty, budget, &mut || true); result.unwrap();
    assert_eq!(turn.required_capacity, Some(1)); assert!(!turn.done);
    let mut scratch = [0; 16];
    let (turn, result) = cursor.advance(source, &mut scratch, budget, &mut || true); result.unwrap();
    assert!(turn.done); assert_eq!(&scratch[..cursor.path_len()], source);
}

fn archive_fixture() -> serde_json::Value { serde_json::from_str(include_str!("archives.json")).unwrap() }
fn archive_bytes(case: &serde_json::Value) -> Vec<u8> { case["bytes"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect() }
fn directory_budget() -> ZipDirectoryBudget { ZipDirectoryBudget { reads: 8, items: 8, copy_bytes: 131072, work: 8, read_work: 0 } }
fn path_budget() -> PackagePathBudget { PackagePathBudget { reads: 8, items: 8, copy_bytes: 8, work: 8, read_work: 0 } }

#[test]
fn intake_enforces_envelope_path_and_local_order_with_one_ready_member() {
    for case in archive_fixture()["cases"].as_array().unwrap() {
        let source = archive_bytes(case); let remaining = case["remaining"].as_u64().unwrap() as usize;
        let mut intake = PackageIntake::new(source.len(), (1 << 30) - remaining, 0).unwrap();
        let mut scratch = vec![0u8; 256]; let mut seen = std::collections::BTreeSet::new(); let mut names = Vec::new(); let mut contents = Vec::new(); let mut current = Vec::new(); let mut failure = None;
        for _ in 0..300_000 {
            match intake.stage() {
                PackageIntakeStage::Preflight | PackageIntakeStage::Directory => {
                    let (step, result) = intake.directory_step(&source, directory_budget(), &mut || true);
                    assert!(step.reads <= 8 && step.items <= 8 && step.work <= 8 && step.copy_bytes <= 131072);
                    if let Err(error) = result { failure = Some(error); break; }
                }
                PackageIntakeStage::Restart => { let grant = intake.next_transition_demand().unwrap(); assert!(intake.restart(grant).1.unwrap()); }
                PackageIntakeStage::Path => { let (_, result) = intake.path_step(&source, &mut scratch, path_budget(), &mut || true); if let Err(error) = result { failure = Some(error); break; } }
                PackageIntakeStage::AwaitAdmission => {
                    let path = std::str::from_utf8(&scratch[..intake.path_len().unwrap()]).unwrap().to_string();
                    let unique = seen.insert(path);
                    let grant = intake.next_transition_demand().unwrap();
                    let (_, result) = intake.admit_path(if unique { PackagePathAdmission::Unique } else { PackagePathAdmission::Duplicate }, grant);
                    if let Err(error) = result { failure = Some(error); break; }
                }
                PackageIntakeStage::Local => { let (_, result) = intake.local_step(&source, directory_budget(), &mut || true); if let Err(error) = result { failure = Some(error); break; } }
                PackageIntakeStage::DecoderAdmission => { let grant = intake.next_transition_demand().unwrap(); assert!(intake.admit_decoder(grant).1.unwrap()); }
                PackageIntakeStage::Decode => {
                    if let Some(bytes) = intake.next_history_allocation_bytes() { intake.reserve_history(bytes).unwrap(); }
                    let range = intake.data_range().unwrap(); let start = range.start + intake.compressed_read().unwrap(); let end = (start + 3).min(range.end);
                    let mut out = [0u8; 3]; let budget = InflateRunBudget { actions: 64, copy_bytes: 65536, copy_overhead: 0, work: 128, read_work: 0 };
                    let (step, result) = intake.decode_step(&source[start..end], end == range.end, &mut out, budget, &mut || true);
                    current.extend_from_slice(&out[..step.written]); if let Err(error) = result { failure = Some(error); break; }
                }
                PackageIntakeStage::CloseEntry => { let grant = intake.next_close_demand().unwrap(); intake.close_step(grant).unwrap(); }
                PackageIntakeStage::MemberReady => {
                    names.push(std::str::from_utf8(&scratch[..intake.path_len().unwrap()]).unwrap().to_string());
                    contents.push(String::from_utf8(std::mem::take(&mut current)).unwrap());
                    let grant = intake.next_transition_demand().unwrap(); assert!(intake.acknowledge_member(grant).1.unwrap());
                }
                PackageIntakeStage::Done => break,
                other => panic!("unexpected intake stage {other:?}"),
            }
        }
        assert_eq!(names, serde_json::from_value::<Vec<String>>(case["names"].clone()).unwrap());
        assert_eq!(contents, serde_json::from_value::<Vec<String>>(case["contents"].clone()).unwrap());
        match case["outcome"].as_str().unwrap() {
            "done" => { assert_eq!(failure, None); assert_eq!(intake.stage(), PackageIntakeStage::Done); }
            "duplicate" => assert_eq!(failure, Some(PackageIntakeError::Duplicate)),
            "unsafe" => assert_eq!(failure, Some(PackageIntakeError::Path(PackagePathError::Unsafe))),
            "too-large" => assert_eq!(failure, Some(PackageIntakeError::Directory(ZipDirectoryError::TooLarge))),
            other => panic!("unknown outcome {other}"),
        }
        intake.begin_close();
        for _ in 0..100 { if intake.terminal_is_empty() { break; } let grant = intake.next_close_demand().unwrap(); intake.close_step(grant).unwrap(); }
        assert!(intake.terminal_is_empty());
    }
}

#[test]
fn cancelling_inflate_retires_the_history_without_a_ready_member() {
    let source = archive_bytes(&archive_fixture()["cases"][0]); let mut intake = PackageIntake::new(source.len(), 0, 0).unwrap(); let mut scratch = [0u8; 256];
    for _ in 0..100_000 {
        match intake.stage() {
            PackageIntakeStage::Preflight | PackageIntakeStage::Directory => { intake.directory_step(&source, directory_budget(), &mut || true).1.unwrap(); }
            PackageIntakeStage::Restart => { let grant = intake.next_transition_demand().unwrap(); intake.restart(grant).1.unwrap(); }
            PackageIntakeStage::Path => { intake.path_step(&source, &mut scratch, path_budget(), &mut || true).1.unwrap(); }
            PackageIntakeStage::AwaitAdmission => { let grant = intake.next_transition_demand().unwrap(); intake.admit_path(PackagePathAdmission::Unique, grant).1.unwrap(); }
            PackageIntakeStage::Local => { intake.local_step(&source, directory_budget(), &mut || true).1.unwrap(); }
            PackageIntakeStage::DecoderAdmission => { let grant = intake.next_transition_demand().unwrap(); intake.admit_decoder(grant).1.unwrap(); }
            PackageIntakeStage::Decode => break,
            other => panic!("unexpected intake stage {other:?}"),
        }
    }
    assert_eq!(intake.stage(), PackageIntakeStage::Decode);
    let allocated = intake.next_history_allocation_bytes().map(|bytes| intake.reserve_history(bytes).unwrap().allocated_bytes).unwrap_or(0);
    intake.begin_close(); let mut released = 0;
    for _ in 0..100 {
        if intake.terminal_is_empty() { break; }
        let grant = intake.next_close_demand().unwrap();
        let progress = intake.close_step(grant).unwrap(); released += progress.released_bytes;
        assert_ne!(intake.stage(), PackageIntakeStage::MemberReady);
    }
    assert!(intake.terminal_is_empty()); assert_eq!(released, allocated);
}

#[test]
fn package_wide_file_limit_is_preflighted_before_path_admission() {
    let source = archive_bytes(&archive_fixture()["cases"][0]);
    let mut intake = PackageIntake::new(source.len(), 0, 4095).unwrap();
    let mut result = None;
    for _ in 0..100_000 {
        let (_, turn) = intake.directory_step(&source, directory_budget(), &mut || true);
        if let Err(error) = turn { result = Some(error); break; }
        assert_eq!(intake.stage(), PackageIntakeStage::Preflight);
    }
    assert_eq!(result, Some(PackageIntakeError::TooManyFiles));
    intake.begin_close(); let demand = intake.next_close_demand().unwrap(); intake.close_step(demand).unwrap(); assert!(intake.terminal_is_empty());
}

#[test]
fn member_owner_uses_neutral_octets_and_refuses_oversized_extents() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("staging.json")).unwrap();
    let max = fixture["maxBytes"].as_u64().unwrap() as usize;
    assert!(PackageMemberBytes::new(max).is_ok());
    assert!(PackageMemberBytes::new(max + 1).is_err());
    for case in fixture["cases"].as_array().unwrap() {
        let text = case["text"].as_str().unwrap().repeat(case["repeat"].as_u64().unwrap_or(1) as usize);
        let source = text.as_bytes();
        assert_eq!(source.len(), case["bytes"].as_u64().unwrap() as usize);
        let owner = PackageMemberBytes::new(source.len()).unwrap();
        assert_eq!(owner.expected_len(), source.len());
        assert_eq!(owner.len(), 0);
        assert_eq!(owner.is_complete(), source.is_empty());
    }
}

#[test]
fn member_pages_use_original_funding_and_transfer_then_retire() {
    use semio_framework_value::{RetainedCloneGrant, effect_fixture};
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("staging.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    for case in fixture["cases"].as_array().unwrap() {
        let text = case["text"].as_str().unwrap().repeat(case["repeat"].as_u64().unwrap_or(1) as usize);
        let mut member = PackageMemberBytes::new(text.len()).unwrap(); let mut allocated = 0;
        for &value in text.as_bytes() {
            while member.bytes().reserved_byte_slots() == 0 {
                let mut actual = None;
                let progress = effect_fixture::with_effect(grant, 1 << 20, &mut actual, |effect| member.reserve(effect)).unwrap();
                assert!(progress.copied_items != 0 || progress.retained_capacity_bytes != 0); allocated += progress.retained_capacity_bytes;
            }
            let mut input = Some(value);
            let denied = effect_fixture::with_effect(RetainedCloneGrant::default(), 1 << 20, &mut None, |effect| member.append(&mut input, effect)).unwrap();
            assert_eq!(denied.result.unwrap().progress(), Default::default()); assert_eq!(input, Some(value));
            let turn = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| member.append(&mut input, effect)).unwrap();
            assert!(turn.result.unwrap().progress().copied_items > 0); assert!(input.is_none());
        }
        assert!(member.is_complete()); assert_eq!(member.bytes().iter().collect::<Vec<_>>(), text.as_bytes());
        let mut output = None;
        assert!(effect_fixture::with_effect(RetainedCloneGrant::default(), 1 << 20, &mut None, |effect| member.handoff(&mut output, effect)).unwrap().is_none());
        assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| member.handoff(&mut output, effect)).unwrap().is_some());
        assert!(member.handoff_demand().is_none());
        let mut retirement = ControlledRetirement::new(output.unwrap()).map_err(|(error, _)| error).unwrap(); let mut released = 0;
        for _ in 0..100_000 {
            if retirement.terminal_is_empty() { break; }
            let turn = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| retirement.step(4096, effect));
            released += effect_fixture::settled(turn).result.unwrap().progress().released_bytes;
        }
        assert!(retirement.terminal_is_empty()); assert!(released >= allocated);
    }
}

#[test]
fn package_ledger_commits_only_verified_members_and_enforces_shared_limits() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("ledger.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut ledger = PackageLedger::from_committed(case["initialFiles"].as_u64().unwrap() as usize, case["initialBytes"].as_u64().unwrap() as usize).unwrap();
        let grant = PackageLedger::transition_demand();
        let result = ledger.reserve(case["reserveBytes"].as_u64().unwrap() as usize, grant).1;
        if case["error"] == "count" { assert_eq!(result, Err(PackageIntakeError::TooManyFiles)); continue; }
        if case["error"] == "bytes" { assert_eq!(result, Err(PackageIntakeError::TooLarge)); continue; }
        assert!(result.unwrap()); assert_eq!(ledger.reserve(0, grant).1, Err(PackageIntakeError::WrongStage));
        if case["commit"].as_bool().unwrap() { assert!(ledger.commit(grant).1.unwrap()); } else { assert!(ledger.cancel(grant).1.unwrap()); }
        assert_eq!(ledger.files(), case["files"].as_u64().unwrap() as usize);
        assert_eq!(ledger.bytes(), case["bytes"].as_u64().unwrap() as usize);
    }
}

#[test]
fn path_index_neutral_fixture_matches_a_standard_set() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("index.json")).unwrap();
    let mut reference = std::collections::BTreeSet::new();
    for (key, accepted) in fixture["keys"].as_array().unwrap().iter().zip(fixture["accepted"].as_array().unwrap()) {
        assert_eq!(reference.insert(key.as_str().unwrap()), accepted.as_bool().unwrap());
    }
}

#[test]
fn paged_path_index_matches_neutral_keys_and_retires_original_pages() {
    use semio_framework_value::{RetainedCloneGrant, effect_fixture};
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("index.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    let mut index = PackagePathIndex::default(); let mut ordinals = std::collections::BTreeMap::new();
    for (number, (key, accepted)) in fixture["keys"].as_array().unwrap().iter().zip(fixture["accepted"].as_array().unwrap()).enumerate() {
        let key = key.as_str().unwrap(); let mut probe = None;
        assert!(effect_fixture::with_effect(RetainedCloneGrant::default(), 1 << 20, &mut None, |effect| index.begin(key.as_bytes(), number, &mut probe, effect)).unwrap().is_none());
        assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| index.begin(key.as_bytes(), number, &mut probe, effect)).unwrap().is_some());
        let mut probe = probe.unwrap();
        for _ in 0..100_000 {
            if probe.is_done() { break; }
            let denied = effect_fixture::with_effect(RetainedCloneGrant::default(), 1 << 20, &mut None, |effect| probe.advance(&mut index, key.as_bytes(), effect)).unwrap();
            assert_eq!(denied, Default::default());
            effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| probe.advance(&mut index, key.as_bytes(), effect)).unwrap();
        }
        assert!(probe.is_done()); assert_eq!(probe.found(), ordinals.get(key).copied());
        if accepted.as_bool().unwrap() { assert!(ordinals.insert(key, number).is_none()); }
        else { assert!(ordinals.contains_key(key)); }
        assert_eq!(index.len(), ordinals.len());
    }
    for key in ["", "a", "abc", "a/z", "missing", "🌍"] {
        let mut probe = None;
        assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| index.begin_lookup(key.as_bytes(), &mut probe, effect)).unwrap().is_some());
        let mut probe = probe.unwrap();
        for _ in 0..100_000 {
            if probe.is_done() { break; }
            effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| probe.advance(&mut index, key.as_bytes(), effect)).unwrap();
        }
        assert!(probe.is_done()); assert_eq!(probe.found(), ordinals.get(key).copied()); assert_eq!(index.len(), ordinals.len());
    }
    let mut cancelled = None;
    assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| index.begin(b"cancelled-path", 9000, &mut cancelled, effect)).unwrap().is_some());
    let mut cancelled = cancelled.unwrap();
    for _ in 0..20 { if cancelled.is_done() { break; } effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| cancelled.advance(&mut index, b"cancelled-path", effect)).unwrap(); }
    assert!(!cancelled.is_done());
    let mut owner = None;
    assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| index.handoff(&mut owner, effect)).unwrap().is_some());
    let mut retirement = ControlledRetirement::new(owner.unwrap()).map_err(|(error, _)| error).unwrap();
    for _ in 0..100_000 {
        if retirement.terminal_is_empty() { break; }
        let turn = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| retirement.step(4096, effect));
        effect_fixture::settled(turn).result.unwrap();
    }
    assert!(retirement.terminal_is_empty());
}

fn verify_package_root_selection(
    snapshot: PackageSnapshotInput,
    fixture: &serde_json::Value,
    grant: semio_framework_value::RetainedCloneGrant,
) -> PackageSnapshotInput {
    use crate::standards::v2_0::subsets::any::io::scene_assembly::package::root_policy::selector::PackageRootSelection;
    use semio_framework_value::{effect_fixture, RetainedCloneGrant};
    const WORK: u64 = 1 << 20;
    let grant = RetainedCloneGrant { maximum_items: 8, ..grant };
    let member = fixture["memberToPreserve"].as_u64().unwrap() as usize;
    let (_, original) = effect_fixture::with_effect(grant, WORK, &mut None, |effect| snapshot.member(member, effect)).unwrap().unwrap();
    let address = std::ptr::from_ref(original) as usize;
    let mut input = Some(snapshot);
    let mut conflicting = PackageRootSelection::default();
    assert!(effect_fixture::with_effect(grant, WORK, &mut None, |effect| input.as_mut().unwrap().begin_name(member, effect)).unwrap().is_some());
    assert!(effect_fixture::with_effect(grant, WORK, &mut None, |effect| conflicting.receive(&mut input, effect)).is_err());
    assert!(effect_fixture::with_effect(grant, WORK, &mut None, |effect| input.as_mut().unwrap().cancel_name(effect)).unwrap().is_some());
    let zero = RetainedCloneGrant::default();
    for compare in [false, true] {
        let mut cancelled = PackageRootSelection::default();
        let pending = |selection: &PackageRootSelection| {
            if compare { selection.has_pending_winner_byte() } else { selection.has_pending_name_byte() }
        };
        assert!(effect_fixture::with_effect(zero, WORK, &mut None, |effect| cancelled.receive(&mut input, effect)).unwrap().is_none());
        assert!(input.is_some());
        assert!(effect_fixture::with_effect(grant, WORK, &mut None, |effect| cancelled.receive(&mut input, effect)).unwrap().is_some());
        assert!(input.is_none());
        for _ in 0..100_000 {
            if pending(&cancelled) { break; }
            effect_fixture::with_effect(grant, WORK, &mut None, |effect| cancelled.step(effect)).unwrap();
        }
        assert!(pending(&cancelled));
        assert!(effect_fixture::with_effect(zero, WORK, &mut None, |effect| cancelled.step(effect)).unwrap().is_none());
        assert!(effect_fixture::with_effect(zero, WORK, &mut None, |effect| cancelled.cancel(effect)).unwrap().is_none());
        assert!(pending(&cancelled));
        assert!(effect_fixture::with_effect(grant, WORK, &mut None, |effect| cancelled.cancel(effect)).unwrap().is_some());
        let mut released = 0;
        for _ in 0..100_000 {
            if cancelled.ready() { break; }
            if let Some(progress) = effect_fixture::with_effect(grant, WORK, &mut None, |effect| cancelled.step(effect)).unwrap() {
                released += progress.released_bytes;
            }
        }
        assert!(cancelled.ready());
        if compare { assert!(released > 0); }
        let (_, winner) = effect_fixture::with_effect(grant, WORK, &mut None, |effect| cancelled.take(&mut input, effect)).unwrap().unwrap();
        assert_eq!(winner, None);
        assert!(input.as_ref().unwrap().path_cursors_idle());
    }

    let mut selector = PackageRootSelection::default();
    assert!(effect_fixture::with_effect(grant, WORK, &mut None, |effect| selector.receive(&mut input, effect)).unwrap().is_some());
    let mut released = 0;
    for _ in 0..100_000 {
        if selector.ready() { break; }
        if let Some(progress) = effect_fixture::with_effect(grant, WORK, &mut None, |effect| selector.step(effect)).unwrap() {
            released += progress.released_bytes;
        }
    }
    assert!(selector.ready());
    assert!(released > 0);
    assert!(effect_fixture::with_effect(zero, WORK, &mut None, |effect| selector.take(&mut input, effect)).unwrap().is_none());
    assert!(input.is_none());
    let (_, winner) = effect_fixture::with_effect(grant, WORK, &mut None, |effect| selector.take(&mut input, effect)).unwrap().unwrap();
    assert_eq!(winner, fixture["winner"].as_u64().map(|value| value as usize));
    let input = input.unwrap();
    assert!(input.path_cursors_idle());
    let (_, original) = effect_fixture::with_effect(grant, WORK, &mut None, |effect| input.member(member, effect)).unwrap().unwrap();
    assert_eq!(std::ptr::from_ref(original) as usize, address);
    input
}

#[test]
fn package_collection_keeps_stable_original_pages_until_snapshot_handoff() {
    use semio_framework_value::{RetainedCloneGrant, effect_fixture};
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("collection.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    let mut collection = PackageCollection::default();
    for (ordinal, row) in fixture["members"].as_array().unwrap().iter().enumerate() {
        let path = row["path"].as_str().unwrap().as_bytes(); let content = row["text"].as_str().unwrap().as_bytes();
        assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| collection.begin_path(path, effect)).unwrap().is_some());
        for _ in 0..100_000 { if collection.path_done() { break; } effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| collection.advance_path(path, effect)).unwrap(); }
        assert!(collection.path_done());
        let (_, found) = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| collection.finish_path(effect)).unwrap().unwrap();
        assert_eq!(found, None); assert_eq!(collection.files(), ordinal);
        assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| collection.begin_member(content.len(), effect)).unwrap().is_some());
        let mut member = PackageMemberBytes::new(content.len()).unwrap();
        for &value in content {
            while member.bytes().reserved_byte_slots() == 0 { effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| member.reserve(effect)).unwrap(); }
            let mut input = Some(value);
            let turn = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| member.append(&mut input, effect)).unwrap(); turn.result.unwrap(); assert!(input.is_none());
        }
        let mut body = None;
        assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| member.handoff(&mut body, effect)).unwrap().is_some());
        while collection.member_slot_demand().unwrap().is_some() { effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| collection.reserve_member_slot(effect)).unwrap(); }
        assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| collection.adopt_verified_member(&mut body, effect)).unwrap().is_some());
        assert!(body.is_none()); assert_eq!(collection.files(), ordinal);
        assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| collection.commit_member(effect)).unwrap().is_some());
    }
    let mut snapshot = None;
    assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| collection.handoff(true, &mut snapshot, effect)).unwrap().is_some());
    let snapshot = snapshot.unwrap(); assert!(snapshot.is_usable());
    assert_eq!(snapshot.member_count(), fixture["count"].as_u64().unwrap() as usize); assert_eq!(snapshot.total_bytes(), fixture["bytes"].as_u64().unwrap() as usize);
    let mut snapshot = verify_package_root_selection(snapshot, &fixture["rootSelection"], grant);
    for row in fixture["cancelLookups"].as_array().unwrap() {
        let path = row["path"].as_str().unwrap().as_bytes();
        assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| snapshot.begin_lookup(path, effect)).unwrap().is_some());
        for _ in 0..row["turns"].as_u64().unwrap() {
            effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| snapshot.advance_lookup(path, effect)).unwrap();
        }
        let complete = row["complete"].as_bool().unwrap();
        if complete {
            for _ in 0..100_000 {
                if snapshot.lookup_done() { break; }
                effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| snapshot.advance_lookup(path, effect)).unwrap();
            }
        }
        assert_eq!(snapshot.lookup_done(), complete);
        let cancellation = PackageSnapshotInput::cancel_lookup_demand();
        let exact = RetainedCloneGrant {
            maximum_items: 1,
            maximum_copy_bytes: cancellation.copy_bytes,
            maximum_capacity_bytes: cancellation.capacity_bytes,
            maximum_release_bytes: cancellation.release_bytes,
            maximum_depth: cancellation.depth,
        };
        let before = snapshot.lookup_demand().unwrap().map(|(demand, work)| (demand.copy_bytes, work));
        for denied in [RetainedCloneGrant::default(), RetainedCloneGrant { maximum_copy_bytes: cancellation.copy_bytes - 1, ..exact }] {
            assert!(effect_fixture::with_effect(denied, 1 << 20, &mut None, |effect| snapshot.cancel_lookup(effect)).unwrap().is_none());
            assert_eq!(snapshot.lookup_done(), complete);
            assert_eq!(snapshot.lookup_demand().unwrap().map(|(demand, work)| (demand.copy_bytes, work)), before);
        }
        let retired = effect_fixture::with_effect(exact, 1 << 20, &mut None, |effect| snapshot.cancel_lookup(effect)).unwrap().unwrap();
        assert_eq!(retired.copied_items, 1);
        assert_eq!(retired.copied_bytes, cancellation.copy_bytes);
        assert!(snapshot.lookup_demand().is_err());
        assert!(snapshot.is_usable());
    }
    for (ordinal, row) in fixture["members"].as_array().unwrap().iter().enumerate() {
        let path = row["path"].as_str().unwrap().as_bytes();
        assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| snapshot.begin_lookup(path, effect)).unwrap().is_some());
        for _ in 0..100_000 { if snapshot.lookup_done() { break; } effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| snapshot.advance_lookup(path, effect)).unwrap(); }
        assert!(snapshot.lookup_done()); let (_, found) = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| snapshot.finish_lookup(effect)).unwrap().unwrap(); assert_eq!(found, Some(ordinal));
        let (_, member) = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| snapshot.member(ordinal, effect)).unwrap().unwrap();
        assert_eq!(member.iter().collect::<Vec<_>>(), row["text"].as_str().unwrap().as_bytes());
        assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| snapshot.begin_name(ordinal, effect)).unwrap().is_some()); let mut name = Vec::new();
        for _ in 0..100_000 { if snapshot.name_done() { break; } let (_, byte) = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| snapshot.advance_name(effect)).unwrap().unwrap(); if let Some(byte) = byte { name.push(byte); } }
        assert!(snapshot.name_done()); assert_eq!(name, path);
        assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| snapshot.finish_name(effect)).unwrap().is_some());
    }
    let mut retirement = ControlledRetirement::new(snapshot).map_err(|(error, _)| error).unwrap();
    for _ in 0..100_000 { if retirement.terminal_is_empty() { break; } let turn = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| retirement.step(4096, effect)); effect_fixture::settled(turn).result.unwrap(); }
    assert!(retirement.terminal_is_empty());
}

#[test]
fn partial_package_handoff_is_retirement_only() {
    use semio_framework_value::{RetainedCloneGrant, effect_fixture};
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    let mut collection = PackageCollection::default(); let path = b"scene.gltf";
    assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| collection.begin_path(path, effect)).unwrap().is_some());
    for _ in 0..100_000 { if collection.path_done() { break; } effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| collection.advance_path(path, effect)).unwrap(); }
    assert!(collection.path_done()); effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| collection.finish_path(effect)).unwrap().unwrap();
    assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| collection.begin_member(2, effect)).unwrap().is_some());
    let mut output = None;
    assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| collection.handoff(true, &mut output, effect)).is_err()); assert!(output.is_none());
    assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| collection.handoff(false, &mut output, effect)).unwrap().is_some());
    let mut partial = output.unwrap(); assert!(!partial.is_usable());
    assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| partial.begin_lookup(path, effect)).is_err());
    let mut retirement = ControlledRetirement::new(partial).map_err(|(error, _)| error).unwrap();
    for _ in 0..100_000 { if retirement.terminal_is_empty() { break; } let turn = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| retirement.step(4096, effect)); effect_fixture::settled(turn).result.unwrap(); }
    assert!(retirement.terminal_is_empty());
}

#[test]
fn interleaved_package_probes_are_owned_by_their_collection() {
    use semio_framework_value::{RetainedCloneGrant, effect_fixture};
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    let mut left = PackageCollection::default(); let mut right = PackageCollection::default(); let key = b"scene.gltf";
    for owner in [&mut left, &mut right] { assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| owner.begin_path(key, effect)).unwrap().is_some()); }
    for _ in 0..100_000 {
        if left.path_done() && right.path_done() { break; }
        if !left.path_done() { effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| left.advance_path(key, effect)).unwrap(); }
        if !right.path_done() { effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| right.advance_path(key, effect)).unwrap(); }
    }
    assert!(left.path_done() && right.path_done());
    for owner in [&mut left, &mut right] {
        let (_, found) = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| owner.finish_path(effect)).unwrap().unwrap(); assert_eq!(found, None);
        let mut partial = None; assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| owner.handoff(false, &mut partial, effect)).unwrap().is_some());
        let mut retirement = ControlledRetirement::new(partial.unwrap()).map_err(|(error, _)| error).unwrap();
        for _ in 0..100_000 { if retirement.terminal_is_empty() { break; } let turn = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| retirement.step(4096, effect)); effect_fixture::settled(turn).result.unwrap(); }
        assert!(retirement.terminal_is_empty());
    }
}

#[test]
fn paged_path_scratch_rewinds_and_overwrites_across_original_pages() {
    use semio_framework_value::{RetainedCloneGrant, effect_fixture};
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("scratch.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    for case in fixture["cases"].as_array().unwrap() {
        let seed = case["seed"].as_str().unwrap(); let input = seed.repeat(case["repeat"].as_u64().unwrap() as usize);
        let expected = case["expected"].as_str().map(str::to_owned).unwrap_or_else(|| seed.repeat(case["expectedRepeat"].as_u64().unwrap() as usize) + case["suffix"].as_str().unwrap());
        let mut scratch = PackagePathScratch::default();
        for &byte in input.as_bytes() {
            while scratch.needs_backing() { effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| scratch.reserve(effect)).unwrap(); }
            let mut input = Some(byte);
            let denied = effect_fixture::with_effect(RetainedCloneGrant::default(), 1 << 20, &mut None, |effect| scratch.append(&mut input, effect)).unwrap(); assert_eq!(denied, Default::default());
            effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| scratch.append(&mut input, effect)).unwrap(); assert!(input.is_none());
        }
        for _ in 0..case["rewind"].as_u64().unwrap() { assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| scratch.rewind(effect)).unwrap().is_some()); }
        for &byte in case["suffix"].as_str().unwrap().as_bytes() {
            while scratch.needs_backing() { effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| scratch.reserve(effect)).unwrap(); }
            let mut input = Some(byte); effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| scratch.append(&mut input, effect)).unwrap(); assert!(input.is_none());
        }
        assert_eq!(scratch.len(), expected.len()); let mut actual = Vec::new();
        for offset in 0..scratch.len() { let (_, byte) = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| scratch.read(offset, effect)).unwrap().unwrap(); actual.push(byte); }
        assert_eq!(actual, expected.as_bytes());
        let mut retired = None; assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| scratch.handoff(&mut retired, effect)).unwrap().is_some());
        let mut close = ControlledRetirement::new(retired.unwrap()).map_err(|(error, _)| error).unwrap();
        for _ in 0..100_000 { if close.terminal_is_empty() { break; } let turn = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| close.step(4096, effect)); effect_fixture::settled(turn).result.unwrap(); }
        assert!(close.terminal_is_empty());
    }
}

#[test]
fn member_owner_accepts_funded_multi_byte_spans_across_page_boundaries() {
    use semio_framework_value::{RetainedCloneGrant, effect_fixture};
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("staging.json")).unwrap();
    let case = fixture["cases"].as_array().unwrap().last().unwrap();
    let input = case["text"].as_str().unwrap().repeat(case["repeat"].as_u64().unwrap() as usize);
    let wide = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    let mut member = PackageMemberBytes::new(input.len()).unwrap(); let mut offset = 0; let mut spans = Vec::new();
    while offset < input.len() {
        while member.bytes().reserved_byte_slots() == 0 { effect_fixture::with_effect(wide, 1 << 20, &mut None, |effect| member.reserve(effect)).unwrap(); }
        let (count, demand, work) = member.next_span_demand(input.len() - offset).unwrap().unwrap(); assert!(count <= 4096 && count > 0);
        let exact = RetainedCloneGrant { maximum_items: count, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: demand.depth };
        if offset == 0 && count > 1 {
            let partial = RetainedCloneGrant { maximum_items: count / 2, ..exact };
            let turn = effect_fixture::with_effect(partial, work, &mut None, |effect| member.append_span(&input.as_bytes()[offset..], effect)).unwrap();
            let (written, progress) = turn.result.unwrap().unwrap(); assert_eq!(written, count / 2); assert!(progress.fits(partial)); assert!(turn.work <= u128::from(work));
            offset += written; spans.push(written); continue;
        }
        let denied = effect_fixture::with_effect(RetainedCloneGrant::default(), work, &mut None, |effect| member.append_span(&input.as_bytes()[offset..], effect)).unwrap(); assert!(denied.result.unwrap().is_none());
        let turn = effect_fixture::with_effect(exact, work, &mut None, |effect| member.append_span(&input.as_bytes()[offset..], effect)).unwrap();
        let (written, progress) = turn.result.unwrap().unwrap(); assert_eq!(written, count); assert_eq!(progress.copied_items, written); assert!(progress.fits(exact)); assert!(turn.work <= u128::from(work));
        offset += written; spans.push(written);
    }
    assert!(spans.iter().any(|&count| count > 1)); assert_eq!(offset, input.len()); assert!(member.is_complete()); assert_eq!(member.bytes().iter().collect::<Vec<_>>(), input.as_bytes());
    assert!(effect_fixture::with_effect(wide, 1 << 20, &mut None, |effect| member.append_span(b"extra", effect)).is_err());
    let mut output = None; assert!(effect_fixture::with_effect(wide, 1 << 20, &mut None, |effect| member.handoff(&mut output, effect)).unwrap().is_some());
    let mut close = ControlledRetirement::new(output.unwrap()).map_err(|(error, _)| error).unwrap();
    for _ in 0..100_000 { if close.terminal_is_empty() { break; } let turn = effect_fixture::with_effect(wide, 1 << 20, &mut None, |effect| close.step(4096, effect)); effect_fixture::settled(turn).result.unwrap(); }
    assert!(close.terminal_is_empty());
}

#[test]
fn prefix_mismatch_cancels_the_winner_name_without_scanning_its_tail() {
    use semio_framework_value::{RetainedCloneGrant, effect_fixture};
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("cancel-name.json")).unwrap();
    let winner = fixture["winnerPrefix"].as_str().unwrap().repeat(fixture["repeat"].as_u64().unwrap() as usize) + fixture["winnerSuffix"].as_str().unwrap();
    let candidate = fixture["candidate"].as_str().unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    let mut collection = PackageCollection::default();
    for path in [winner.as_bytes(), candidate.as_bytes()] {
        effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| collection.begin_path(path, effect)).unwrap().unwrap();
        for _ in 0..100_000 { if collection.path_done() { break; } effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| collection.advance_path(path, effect)).unwrap(); }
        assert!(collection.path_done()); let (_, found) = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| collection.finish_path(effect)).unwrap().unwrap(); assert_eq!(found, None);
        effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| collection.begin_member(0, effect)).unwrap().unwrap();
        let mut member = PackageMemberBytes::new(0).unwrap(); let mut body = None;
        effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| member.handoff(&mut body, effect)).unwrap().unwrap();
        while collection.member_slot_demand().unwrap().is_some() { effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| collection.reserve_member_slot(effect)).unwrap(); }
        effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| collection.adopt_verified_member(&mut body, effect)).unwrap().unwrap();
        effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| collection.commit_member(effect)).unwrap().unwrap();
    }
    let mut snapshot = None; effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| collection.handoff(true, &mut snapshot, effect)).unwrap().unwrap(); let mut snapshot = snapshot.unwrap();
    let ordinal = fixture["expectedWinner"].as_u64().unwrap() as usize;
    effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| snapshot.begin_name(ordinal, effect)).unwrap().unwrap();
    let mut first = None; let mut turns = 0;
    while first.is_none() { let (_, byte) = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| snapshot.advance_name(effect)).unwrap().unwrap(); first = byte; turns += 1; }
    assert!(turns <= fixture["maxWinnerReadTurns"].as_u64().unwrap() as usize); assert!(first.unwrap() < candidate.as_bytes()[0]); assert!(!snapshot.name_done());
    assert!(effect_fixture::with_effect(RetainedCloneGrant::default(), 1 << 20, &mut None, |effect| snapshot.cancel_name(effect)).unwrap().is_none());
    assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| snapshot.cancel_name(effect)).unwrap().is_some());
    assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| snapshot.begin_name(1, effect)).unwrap().is_some());
    assert!(effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| snapshot.cancel_name(effect)).unwrap().is_some());
    let mut retirement = ControlledRetirement::new(snapshot).map_err(|(error, _)| error).unwrap();
    for _ in 0..100_000 { if retirement.terminal_is_empty() { break; } let turn = effect_fixture::with_effect(grant, 1 << 20, &mut None, |effect| retirement.step(4096, effect)); effect_fixture::settled(turn).result.unwrap(); }
    assert!(retirement.terminal_is_empty());
}

#[test]
fn cancelling_preflight_pays_fixed_directory_frame_before_terminal() {
    let source = archive_bytes(&archive_fixture()["cases"][0]); let mut intake = PackageIntake::new(source.len(), 0, 0).unwrap(); intake.begin_close();
    let demand = intake.next_close_demand().unwrap(); assert!(demand.copy_bytes > 0);
    let denied = PackageCloseBudget { copy_bytes: demand.copy_bytes - 1, ..demand }; let turn = intake.close_step(denied).unwrap();
    assert_eq!(turn.items, 0); assert!(!intake.terminal_is_empty());
    let turn = intake.close_step(demand).unwrap(); assert_eq!(turn.copy_bytes, demand.copy_bytes); assert!(!turn.done);
    let demand = intake.next_close_demand().unwrap(); intake.close_step(demand).unwrap(); assert!(intake.terminal_is_empty());
}
