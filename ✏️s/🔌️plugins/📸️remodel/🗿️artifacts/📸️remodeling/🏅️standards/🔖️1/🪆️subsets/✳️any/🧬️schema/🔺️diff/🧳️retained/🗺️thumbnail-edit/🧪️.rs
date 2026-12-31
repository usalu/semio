use super::*;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::default_remodeling_scene;
use super::super::super::retained_test_support::{grant, receipt, retire};
use semio_framework_value_clone_source_testing::drive::drive_reply;

#[test]
fn neutral_rows_transfer_and_close_under_quoted_receipts() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️thumbnail-rows/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let binding = ThumbnailBinding { source_content_id: "source-a".into(), recipe: "rgba-box-png-v1".into(), blob: None, failure: Some("failed".into()) };
        let mut map = ThumbnailBindingStore::default();
        for key in case["initial"].as_array().unwrap() { map.cold_insert(key.as_str().unwrap().into(), binding.clone()); }
        let key = case["key"].as_str().unwrap().to_string();
        let mut edit = if case["operation"] == "insert" { ThumbnailRowEdit::insert(map, key, binding) } else { ThumbnailRowEdit::remove(map, key) };
        for _ in 0..10000 {
            if edit.ready() { break; }
            let quote = edit.quote(4096).unwrap();
            let demand = edit.demand(4096, quote).unwrap();
            let funded = grant(demand);
            let work = edit.work_demand(4096, quote).unwrap();
            let turn = drive_reply(funded, work, receipt, |effect, reply, recover| edit.advance(4096, quote, effect, reply, recover));
            assert!(turn.result.unwrap().progress().fits(funded));
        }
        assert!(edit.ready(), "{}", case["id"]);
        assert_eq!(edit.refused(), case["refused"] == true, "{}", case["id"]);
        let mut output = None;
        let funded = grant(edit.take_demand());
        let work = edit.take_work_demand();
        drive_reply(funded, work, receipt, |effect, reply, _| edit.take(&mut output, effect, reply)).result.unwrap();
        let output = output.expect("output map");
        if case["refused"] != true {
            let actual: Vec<_> = output.iter().map(|(key, _)| key.as_str()).collect();
            let expected: Vec<_> = case["expected"].as_array().unwrap().iter().map(|key| key.as_str().unwrap()).collect();
            assert_eq!(actual, expected);
        }
        let funded = grant(edit.begin_close_demand());
        let work = edit.begin_close_work_demand();
        drive_reply(funded, work, receipt, |effect, reply, _| edit.begin_close(effect, reply)).result.unwrap();
        for _ in 0..10000 {
            if edit.terminal_is_empty() { break; }
            let demand = edit.close_demand(4096).unwrap();
            let funded = grant(demand);
            let work = edit.close_work_demand(4096).unwrap();
            let turn = drive_reply(funded, work, receipt, |effect, reply, recover| edit.close(4096, effect, reply, recover));
            assert!(turn.result.unwrap().progress().fits(funded));
        }
        assert!(edit.terminal_is_empty());
        retire(output);
    }
}

#[test]
fn denied_turn_and_cancel_retire_original_workspace() {
    let binding = ThumbnailBinding { source_content_id: "source-a".into(), recipe: "rgba-box-png-v1".into(), blob: None, failure: Some("failed".into()) };
    let mut edit = ThumbnailRowEdit::insert(ThumbnailBindingStore::default(), "8:source-argba-box-png-v1".into(), binding);
    let quote = edit.quote(4096).unwrap();
    let denied = drive_reply(RetainedCloneGrant::default(), 0, receipt, |effect, reply, recover| edit.advance(4096, quote, effect, reply, recover));
    assert_eq!(denied.result.unwrap().progress(), Default::default());
    assert!(!edit.ready());
    let funded = grant(edit.begin_close_demand());
    let work = edit.begin_close_work_demand();
    drive_reply(funded, work, receipt, |effect, reply, _| edit.begin_close(effect, reply)).result.unwrap();
    for _ in 0..10000 {
        if edit.terminal_is_empty() { break; }
        let demand = edit.close_demand(4096).unwrap();
        let funded = grant(demand);
        let work = edit.close_work_demand(4096).unwrap();
        let turn = drive_reply(funded, work, receipt, |effect, reply, recover| edit.close(4096, effect, reply, recover));
        assert!(turn.result.unwrap().progress().fits(funded));
    }
    assert!(edit.terminal_is_empty());
}

#[test]
fn only_one_insert_or_remove_without_other_lanes_is_admitted() {
    let binding = ThumbnailBinding { source_content_id: "source-a".into(), recipe: "rgba-box-png-v1".into(), blob: None, failure: Some("failed".into()) };
    let insert = RemodelingRow::Insert { entity: RemodelingThumbnailBindingEntry { key: "8:source-argba-box-png-v1".into(), binding } };
    let only = RemodelingDiff { thumbnail_bindings: Some(RemodelingRows { rows: vec![insert.clone()] }), ..Default::default() };
    assert!(thumbnail_only_row(&only).is_some());
    let mixed = RemodelingDiff { id: Some("mixed".into()), ..only.clone() };
    assert!(thumbnail_only_row(&mixed).is_none());
    let multiple = RemodelingDiff { thumbnail_bindings: Some(RemodelingRows { rows: vec![insert.clone(), insert] }), ..Default::default() };
    assert!(thumbnail_only_row(&multiple).is_none());
    let remove = RemodelingDiff { thumbnail_bindings: Some(RemodelingRows { rows: vec![RemodelingRow::Remove { key: "k".into() }] }), ..Default::default() };
    assert!(thumbnail_only_row(&remove).is_some());
    let patch = RemodelingDiff { thumbnail_bindings: Some(RemodelingRows { rows: vec![RemodelingRow::Patch { key: "k".into(), patch: RemodelingNoPatch {} }] }), ..Default::default() };
    assert!(thumbnail_only_row(&patch).is_none());
}

#[test]
fn paid_commit_handoff_preserves_unfunded_inputs() {
    let binding = ThumbnailBinding { source_content_id: "source-a".into(), recipe: "rgba-box-png-v1".into(), blob: None, failure: Some("failed".into()) };
    let mut scene = default_remodeling_scene();
    scene.thumbnail_bindings.cold_insert("held".into(), binding.clone());
    let original = scene.thumbnail_bindings.clone();
    let mut row = Some(RemodelingRow::Insert { entity: RemodelingThumbnailBindingEntry { key: "8:source-argba-box-png-v1".into(), binding } });
    let mut edit = None;
    let denied = drive_reply(RetainedCloneGrant::default(), 0, receipt, |effect, reply, _| begin_commit(&mut scene, &mut row, &mut edit, effect, reply));
    assert_eq!(denied.result.unwrap().progress(), Default::default());
    assert_eq!(scene.thumbnail_bindings, original);
    assert!(row.is_some() && edit.is_none());
    let funded = grant(begin_commit_demand());
    let turn = drive_reply(funded, 1, receipt, |effect, reply, _| begin_commit(&mut scene, &mut row, &mut edit, effect, reply));
    assert!(turn.result.unwrap().progress().fits(funded));
    assert!(scene.thumbnail_bindings.is_empty());
    assert!(row.is_none());
    let mut edit = edit.expect("cursor receives original map and row");
    let funded = grant(edit.begin_close_demand());
    let work = edit.begin_close_work_demand();
    drive_reply(funded, work, receipt, |effect, reply, _| edit.begin_close(effect, reply)).result.unwrap();
    for _ in 0..10000 {
        if edit.terminal_is_empty() { break; }
        let demand = edit.close_demand(4096).unwrap();
        let funded = grant(demand);
        let work = edit.close_work_demand(4096).unwrap();
        let turn = drive_reply(funded, work, receipt, |effect, reply, recover| edit.close(4096, effect, reply, recover));
        assert!(turn.result.unwrap().progress().fits(funded));
    }
    assert!(edit.terminal_is_empty());
    retire(original);
}

#[test]
fn paid_commit_handoff_returns_the_map_without_discarding_the_old_owner() {
    let binding = ThumbnailBinding { source_content_id: "source-a".into(), recipe: "rgba-box-png-v1".into(), blob: None, failure: Some("failed".into()) };
    let mut scene = default_remodeling_scene();
    let mut staged = ThumbnailBindingStore::default();
    staged.cold_insert("8:source-argba-box-png-v1".into(), binding);
    let mut output = Some(staged);
    let denied = drive_reply(RetainedCloneGrant::default(), 0, receipt, |effect, reply, _| finish_commit(&mut scene, &mut output, effect, reply));
    assert_eq!(denied.result.unwrap().progress(), Default::default());
    assert!(scene.thumbnail_bindings.is_empty());
    assert_eq!(output.as_ref().unwrap().len(), 1);
    let funded = grant(finish_commit_demand());
    let turn = drive_reply(funded, 1, receipt, |effect, reply, _| finish_commit(&mut scene, &mut output, effect, reply));
    assert!(turn.result.unwrap().progress().fits(funded));
    assert_eq!(scene.thumbnail_bindings.len(), 1);
    assert!(output.as_ref().unwrap().is_empty());
    retire(output.take().unwrap());
    retire(std::mem::take(&mut scene.thumbnail_bindings));
}

#[test]
fn commit_handoff_rejects_unsupported_rows_before_transfer() {
    let mut scene = default_remodeling_scene();
    let mut row = Some(RemodelingRow::Patch { key: "k".into(), patch: RemodelingNoPatch {} });
    let mut edit = None;
    let funded = grant(begin_commit_demand());
    let turn = drive_reply(funded, 1, receipt, |effect, reply, _| begin_commit(&mut scene, &mut row, &mut edit, effect, reply));
    assert!(turn.result.is_err());
    assert!(scene.thumbnail_bindings.is_empty());
    assert!(row.is_some() && edit.is_none());
    retire(row.take().unwrap());
}

#[test]
fn supported_row_projects_from_the_original_diff() {
    use semio_framework_value_clone_source_testing::FixtureSource;
    let diff = FixtureSource::from_owner(RemodelingDiff { thumbnail_bindings: Some(RemodelingRows { rows: vec![RemodelingRow::Remove { key: "k".into() }] }), ..Default::default() });
    let source = thumbnail_row_source(diff.borrow()).expect("supported original row");
    assert!(matches!(source.get(), RemodelingRow::Remove { key } if key == "k"));
    let mixed = FixtureSource::from_owner(RemodelingDiff { id: Some("mixed".into()), thumbnail_bindings: Some(RemodelingRows { rows: vec![RemodelingRow::Remove { key: "k".into() }] }), ..Default::default() });
    assert!(thumbnail_row_source(mixed.borrow()).is_err());
}

#[test]
fn central_owner_holds_the_row_and_cursor_only_after_paid_transfers() {
    use protocol::RetainedDiffApply;
    let binding = ThumbnailBinding { source_content_id: "source-a".into(), recipe: "rgba-box-png-v1".into(), blob: None, failure: Some("failed".into()) };
    let mut scene = default_remodeling_scene();
    scene.thumbnail_bindings.cold_insert("held".into(), binding.clone());
    let mut row = Some(RemodelingRow::Insert { entity: RemodelingThumbnailBindingEntry { key: "8:source-argba-box-png-v1".into(), binding } });
    let mut owner = RemodelingApply::default();
    let denied = drive_reply(RetainedCloneGrant::default(), 0, receipt, |effect, reply, _| owner.thumbnail_handoff.receive(&mut row, effect, reply));
    assert_eq!(denied.result.unwrap().progress(), Default::default());
    assert!(row.is_some() && owner.thumbnail_handoff.is_empty());
    let funded = grant(ThumbnailHandoff::receive_demand());
    let turn = drive_reply(funded, 1, receipt, |effect, reply, _| owner.thumbnail_handoff.receive(&mut row, effect, reply));
    assert!(turn.result.unwrap().progress().fits(funded));
    assert!(row.is_none() && !owner.thumbnail_handoff.is_empty());
    assert!(!owner.terminal_is_empty());
    let funded = grant(begin_commit_demand());
    drive_reply(funded, 1, receipt, |effect, reply, _| owner.thumbnail_handoff.begin(&mut scene, effect, reply)).result.unwrap();
    let mut edit = None;
    let funded = grant(ThumbnailHandoff::take_edit_demand());
    drive_reply(funded, 1, receipt, |effect, reply, _| owner.thumbnail_handoff.take_edit(&mut edit, effect, reply)).result.unwrap();
    assert!(owner.thumbnail_handoff.is_empty());
    let mut edit = edit.expect("central cursor transfer");
    let funded = grant(edit.begin_close_demand());
    let work = edit.begin_close_work_demand();
    drive_reply(funded, work, receipt, |effect, reply, _| edit.begin_close(effect, reply)).result.unwrap();
    for _ in 0..10000 {
        if edit.terminal_is_empty() { break; }
        let funded = grant(edit.close_demand(4096).unwrap());
        let work = edit.close_work_demand(4096).unwrap();
        drive_reply(funded, work, receipt, |effect, reply, recover| edit.close(4096, effect, reply, recover)).result.unwrap();
    }
    assert!(edit.terminal_is_empty());
}

#[test]
fn central_close_denial_keeps_the_prepared_row_owned() {
    use protocol::RetainedDiffApply;
    let mut owner = RemodelingApply::default();
    let mut row = Some(RemodelingRow::Remove { key: "k".into() });
    let funded = grant(ThumbnailHandoff::receive_demand());
    drive_reply(funded, 1, receipt, |effect, reply, _| owner.thumbnail_handoff.receive(&mut row, effect, reply)).result.unwrap();
    owner.begin_close();
    assert!(!owner.terminal_is_empty());
    assert!(owner.close_work_demand(4096).unwrap() > 0);
    let denied = drive_reply(RetainedCloneGrant::default(), 0, receipt, |effect, reply, recover| owner.close_reply(None, 4096, effect, reply, recover));
    assert_eq!(denied.result.unwrap().progress(), Default::default());
    assert!(!owner.terminal_is_empty());
    let funded = grant(ThumbnailHandoff::receive_demand());
    drive_reply(funded, 1, receipt, |effect, reply, _| owner.thumbnail_handoff.take_row(&mut row, effect, reply)).result.unwrap();
    retire(row.take().unwrap());
    assert!(owner.terminal_is_empty());
}

#[test]
fn central_handoff_prepares_original_row_under_grants_and_closes() {
    use protocol::RetainedDiffApply;
    use semio_framework_value_clone_source_testing::FixtureSource;
    let diff = FixtureSource::from_owner(RemodelingDiff { thumbnail_bindings: Some(RemodelingRows { rows: vec![RemodelingRow::Remove { key: "k".into() }] }), ..Default::default() });
    let mut owner = RemodelingApply::default();
    let denied = drive_reply(RetainedCloneGrant::default(), 0, receipt, |effect, reply, recover| owner.thumbnail_handoff.prepare(diff.borrow(), 4096, 4096, effect, reply, recover));
    assert_eq!(denied.result.unwrap().progress(), Default::default());
    for _ in 0..10000 {
        if owner.thumbnail_handoff.row_ready() { break; }
        let demand = owner.thumbnail_handoff.prepare_demand(diff.borrow(), 4096, 4096).unwrap();
        let work = owner.thumbnail_handoff.prepare_work_demand(diff.borrow(), 4096, 4096).unwrap();
        let funded = grant(demand);
        let turn = drive_reply(funded, work, receipt, |effect, reply, recover| owner.thumbnail_handoff.prepare(diff.borrow(), 4096, 4096, effect, reply, recover));
        assert!(turn.result.unwrap().progress().fits(funded));
    }
    assert!(owner.thumbnail_handoff.row_ready());
    owner.begin_close();
    for _ in 0..10000 {
        if owner.terminal_is_empty() { break; }
        let demand = owner.close_demand(4096).unwrap();
        let work = owner.close_work_demand(4096).unwrap();
        let funded = grant(demand);
        let turn = drive_reply(funded, work, receipt, |effect, reply, recover| owner.close_reply(None, 4096, effect, reply, recover));
        assert!(turn.result.unwrap().progress().fits(funded));
    }
    assert!(owner.terminal_is_empty());
}

#[test]
fn single_row_preflight_resolves_a_key_under_paid_turns() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️thumbnail-rows/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let binding = ThumbnailBinding { source_content_id: "source-a".into(), recipe: "rgba-box-png-v1".into(), blob: None, failure: Some("failed".into()) };
        let mut scene = default_remodeling_scene();
        for key in case["initial"].as_array().unwrap() { scene.thumbnail_bindings.cold_insert(key.as_str().unwrap().into(), binding.clone()); }
        let key = case["key"].as_str().unwrap().to_string();
        let row = if case["operation"] == "insert" { RemodelingRow::Insert { entity: RemodelingThumbnailBindingEntry { key, binding } } } else { RemodelingRow::Remove { key } };
        let diff = RemodelingDiff { thumbnail_bindings: Some(RemodelingRows { rows: vec![row] }), ..Default::default() };
        let mut scan = ThumbnailScan::default();
        let denied = drive_reply(RetainedCloneGrant::default(), 0, receipt, |effect, reply, _| scan.advance(&diff, &scene, effect, reply));
        assert_eq!(denied.result.unwrap().progress(), Default::default());
        assert_eq!(scan.status(), ThumbnailScanStatus::Pending);
        let funded = grant(ThumbnailScan::demand());
        for _ in 0..10000 {
            if scan.status() != ThumbnailScanStatus::Pending { break; }
            let turn = drive_reply(funded, ThumbnailScan::work_demand(), receipt, |effect, reply, _| scan.advance(&diff, &scene, effect, reply));
            assert!(turn.result.unwrap().progress().fits(funded));
        }
        let expected = if case["refused"] == true { ThumbnailScanStatus::Refused } else { ThumbnailScanStatus::Ready };
        assert_eq!(scan.status(), expected, "{}", case["id"]);
        retire(std::mem::take(&mut scene.thumbnail_bindings));
    }
}

#[test]
fn preflight_scan_matches_ordered_map_for_shared_prefixes() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️thumbnail-rows/🔣️.json")).unwrap();
    let law = &fixture["sharedPrefixScan"];
    let prefix = law["prefix"].as_str().unwrap();
    let maximum_turns = law["maximumTurns"].as_u64().unwrap();
    assert_eq!(SCAN_KEY_BYTES as u64, law["comparedBytesPerTurn"].as_u64().unwrap());
    let binding = ThumbnailBinding { source_content_id: "source-a".into(), recipe: "rgba-box-png-v1".into(), blob: None, failure: Some("failed".into()) };
    let mut scene = default_remodeling_scene();
    let mut oracle = std::collections::BTreeMap::new();
    for index in (0..64).step_by(2) {
        let key = format!("{prefix}{index:03}");
        scene.thumbnail_bindings.cold_insert(key.clone(), binding.clone());
        oracle.insert(key, ());
    }
    for index in 0..64 {
        let key = format!("{prefix}{index:03}");
        for insert in [false, true] {
            let row = if insert { RemodelingRow::Insert { entity: RemodelingThumbnailBindingEntry { key: key.clone(), binding: binding.clone() } } } else { RemodelingRow::Remove { key: key.clone() } };
            let diff = RemodelingDiff { thumbnail_bindings: Some(RemodelingRows { rows: vec![row] }), ..Default::default() };
            let mut scan = ThumbnailScan::default();
            let funded = grant(ThumbnailScan::demand());
            let mut turns = 0;
            while scan.status() == ThumbnailScanStatus::Pending {
                let result = drive_reply(funded, ThumbnailScan::work_demand(), receipt, |effect, reply, _| scan.advance(&diff, &scene, effect, reply));
                assert!(result.result.unwrap().progress().fits(funded));
                turns += 1;
                assert!(turns <= maximum_turns);
            }
            let expected = if oracle.contains_key(&key) == insert { ThumbnailScanStatus::Refused } else { ThumbnailScanStatus::Ready };
            assert_eq!(scan.status(), expected, "{key} insert={insert}");
        }
    }
    retire(std::mem::take(&mut scene.thumbnail_bindings));
}

#[test]
fn central_route_prepares_and_exchanges_the_unpublished_map() {
    use protocol::{RetainedDiffApply, RetainedDiffPreflightAdvance};
    use semio_framework_value_clone_source_testing::FixtureSource;

    let binding = ThumbnailBinding { source_content_id: "source-a".into(), recipe: "rgba-box-png-v1".into(), blob: None, failure: Some("failed".into()) };
    let key = "8:source-argba-box-png-v1";
    let original = FixtureSource::from_owner(default_remodeling_scene());
    let diff = FixtureSource::from_owner(RemodelingDiff {
        thumbnail_bindings: Some(RemodelingRows { rows: vec![RemodelingRow::Insert {
            entity: RemodelingThumbnailBindingEntry { key: key.into(), binding: binding.clone() },
        }] }),
        ..Default::default()
    });
    let mut scene = default_remodeling_scene();
    let mut owner = RemodelingApply::default();
    let mut ready = false;
    for _ in 0..10000 {
        let (demand, work) = owner.thumbnail_route.preflight_demand(&owner.thumbnail_handoff, diff.borrow(), 4096, 4096).unwrap();
        let funded = grant(demand);
        let turn = drive_reply::<RetainedDiffPreflightAdvance, OriginalRetirementFailure>(funded, work, |answer| match answer { Ok(step) => step.progress(), Err(error) => error.retained_progress() }, |effect, reply, recover| {
            owner.thumbnail_route.preflight_reply(&mut owner.thumbnail_handoff, diff.borrow(), original.borrow(), 4096, 4096, effect, reply, recover)
        });
        let result = turn.result.unwrap();
        assert!(result.progress().fits(funded));
        if let RetainedDiffPreflightAdvance::Ready(_, accepted) = result {
            assert!(accepted);
            ready = true;
            break;
        }
    }
    assert!(ready);
    assert!(owner.commit_requires_reply());
    let denied = drive_reply(RetainedCloneGrant::default(), 0, receipt, |effect, reply, recover| {
        owner.thumbnail_route.commit_reply(&mut owner.thumbnail_handoff, &mut scene, None, 4096, 0, effect, reply, recover)
    });
    assert_eq!(denied.result.unwrap().progress(), Default::default());
    let mut completed = false;
    for _ in 0..10000 {
        let demand = owner.commit_demand(diff.borrow(), original.borrow(), &scene, 4096).unwrap();
        let work = owner.commit_work_demand(diff.borrow(), original.borrow(), &scene, 4096).unwrap();
        let funded = grant(demand);
        let turn = drive_reply(funded, work, receipt, |effect, reply, recover| {
            owner.thumbnail_route.commit_reply(&mut owner.thumbnail_handoff, &mut scene, None, 4096, work, effect, reply, recover)
        });
        let step = turn.result.unwrap();
        assert!(step.progress().fits(funded));
        if matches!(step, RetainedCloneStep::Complete(_)) {
            completed = true;
            break;
        }
        assert!(scene.thumbnail_bindings.is_empty());
    }
    assert!(completed);
    assert_eq!(scene.thumbnail_bindings.get(key), Some(&binding));
    owner.begin_close();
    for _ in 0..10000 {
        if owner.terminal_is_empty() { break; }
        let funded = grant(owner.close_demand(4096).unwrap());
        let work = owner.close_work_demand(4096).unwrap();
        let turn = drive_reply(funded, work, receipt, |effect, reply, recover| owner.close_reply(None, 4096, effect, reply, recover));
        assert!(turn.result.unwrap().progress().fits(funded));
    }
    assert!(owner.terminal_is_empty());
    retire(std::mem::take(&mut scene.thumbnail_bindings));
}

#[test]
fn prepared_row_can_close_after_each_paid_frontier() {
    use protocol::RetainedDiffApply;
    use semio_framework_value_clone_source_testing::FixtureSource;
    fn exercise(cut: Option<usize>) -> usize {
        let diff = FixtureSource::from_owner(RemodelingDiff { thumbnail_bindings: Some(RemodelingRows { rows: vec![RemodelingRow::Remove { key: "shared-prefix-thumbnail".into() }] }), ..Default::default() });
        let mut owner = RemodelingApply::default();
        let mut turns = 0;
        while !owner.thumbnail_handoff.row_ready() && cut.is_none_or(|cut| turns < cut) {
            let demand = owner.thumbnail_handoff.prepare_demand(diff.borrow(), 4096, 4096).unwrap();
            let work = owner.thumbnail_handoff.prepare_work_demand(diff.borrow(), 4096, 4096).unwrap();
            let funded = grant(demand);
            let turn = drive_reply(funded, work, receipt, |effect, reply, recover| owner.thumbnail_handoff.prepare(diff.borrow(), 4096, 4096, effect, reply, recover));
            assert!(turn.result.unwrap().progress().fits(funded), "turn {turns}");
            turns += 1;
            assert!(turns < 10000);
        }
        if cut.is_none() { assert!(owner.thumbnail_handoff.row_ready()); }
        owner.begin_close();
        for _ in 0..10000 {
            if owner.terminal_is_empty() { break; }
            let funded = grant(owner.close_demand(4096).unwrap());
            let work = owner.close_work_demand(4096).unwrap();
            let turn = drive_reply(funded, work, receipt, |effect, reply, recover| owner.close_reply(None, 4096, effect, reply, recover));
            assert!(turn.result.unwrap().progress().fits(funded), "cut {cut:?}");
        }
        assert!(owner.terminal_is_empty(), "cut {cut:?}");
        turns
    }
    let turns = exercise(None);
    for cut in 0..=turns { exercise(Some(cut)); }
}
