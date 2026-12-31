//! 🧪️ Every rearranging command over the shared scene fixture, applied and checked against its expected poses.

use super::*;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../../🖼️scene/🧪️tests/🧫️fixtures/🔣️.json")).expect("scene fixture")
}

fn document() -> Nest2dSnapshot {
    semio_framework_pack_json::from_json_str(&fixture()["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture document")
}

fn applied(document: &Nest2dSnapshot, mutations: &[Nest2dMutation]) -> Nest2dSnapshot {
    mutations.iter().fold(document.clone(), |state, mutation| protocol::apply_mutation(&state, mutation).expect("applies").0)
}

#[test]
fn pin_does_not_adopt_a_reported_overlapping_pose() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/reported-pin-overlap.json")).unwrap();
    let key = Nest2dInstanceKey { part_id: "part".into(), copy: 0 };
    for case in fixture.as_array().unwrap() {
        let copy_state = |name: &str, x| match name {
            "waiting" => CopyState2d::Waiting,
            "reserved" => CopyState2d::Reserved,
            _ => CopyState2d::Placed { placement: Nest2dPlacement {
                part_id: key.part_id.clone(), stock_id: "stock".into(), pose: Nest2dPose { x, ..Default::default() }, pinned: name == "pinned",
                ..Default::default()
            } },
        };
        let change = CopyStateChange {
            key: key.clone(),
            expected: copy_state(case["before"].as_str().unwrap(), 0.0),
            replacement: copy_state(case["after"].as_str().unwrap(), case["shift"].as_f64().unwrap()),
        };
        let mutation = Nest2dMutation::ChangeCopyStates(ChangeCopyStates { changes: vec![change], part_sources: None, stock_sources: None, packing_source: None });
        let reported = if case["reported"].as_bool().unwrap() { std::slice::from_ref(&key) } else { &[] };
        assert_eq!(adopts_reported_overlap(&[mutation], reported), case["refused"].as_bool().unwrap());
    }
}

#[test]
fn every_fixture_operation_lands_on_its_poses() {
    let document = document();
    for case in fixture()["operations"].as_array().unwrap() {
        let keys: Vec<String> = case["keys"].as_array().unwrap().iter().map(|key| key.as_str().unwrap().to_string()).collect();
        let number = |value: &serde_json::Value| value.as_f64().unwrap();
        let mutations = match case["command"].as_str().unwrap() {
            "shift" => shift(&document, &keys, number(&case["by"][0]), number(&case["by"][1])),
            "align-left" => align(&document, &keys, Edge::Left),
            "rotate" => rotate(&document, &keys, number(&case["degrees"])),
            "mirror" => mirror(&document, &keys),
            "duplicate" => duplicate(&document, &keys),
            "pin-all" => set_all_pinned(&document, true),
            "clear-unpinned" => clear_unpinned(&document),
            other => panic!("unknown command {other}"),
        };
        let next = applied(&document, &mutations);
        for (key, pose) in case["poses"].as_object().into_iter().flatten() {
            let found = next.placements.iter().find(|placement| placement.key().to_string() == *key).unwrap_or_else(|| panic!("{}: {key}", case["id"]));
            for (actual, expected) in [found.pose.x, found.pose.y, found.pose.angle].into_iter().zip(pose.as_array().unwrap()) {
                assert!((actual - number(expected)).abs() < 1e-9, "{}: {key} {:?}", case["id"], found.pose);
            }
        }
        if case["poses"].as_object().is_some_and(serde_json::Map::is_empty) {
            assert!(mutations.is_empty(), "{}", case["id"]);
        }
        if let Some(quantity) = case["quantity"]["a"].as_u64() {
            assert_eq!(u64::from(next.parts[0].quantity), quantity);
        }
        if let Some(pinned) = case["pinned"].as_array() {
            assert_eq!(next.placements.iter().filter(|placement| placement.pinned).count(), pinned.len());
        }
        if let Some(placed) = case["placed"].as_array() {
            assert_eq!(serde_json::json!(next.placements.iter().map(|placement| placement.key().to_string()).collect::<Vec<_>>()), serde_json::Value::Array(placed.clone()));
        }
    }
}

#[test]
fn a_drop_pins_in_the_same_entry_when_asked() {
    let document = document();
    let grabbed = targets(&document, &["copy:a#0".into()]);
    let rows = drag_positions_at(&document, &scene::sheets(&document), &grabbed, [1.0, 1.0], [61.0, 31.0], DragIntent::Drop { pin: true, snap: false });
    let mutations = guarded_moves(&document, rows);
    assert_eq!(mutations.len(), 1, "one history entry");
    let next = applied(&document, &mutations);
    let moved = next.placements.iter().find(|placement| placement.key().to_string() == "a#0").unwrap();
    assert_eq!((moved.pose.x, moved.pose.y, moved.pinned), (60.0, 30.0, true));
}

#[test]
fn filling_places_only_the_missing_copies() {
    let document = document();
    let next = applied(&document, &fill_remaining(&document, &[]).expect("fits"));
    assert_eq!(next.placements.len(), 4);
    for placement in &document.placements {
        assert!(next.placements.contains(placement), "existing placements stay");
    }
}

#[test]
fn rotate_drags_snap_to_what_the_part_allows() {
    let document = document();
    for case in fixture()["snaps"].as_array().unwrap() {
        let keys: Vec<String> = case["keys"].as_array().unwrap().iter().map(|key| key.as_str().unwrap().to_string()).collect();
        let degrees = case["degrees"].as_f64().unwrap();
        assert!((turn_angle(&document, &keys, degrees, true) - case["snapped"].as_f64().unwrap()).abs() < 1e-9, "{case}");
        assert_eq!(turn_angle(&document, &keys, degrees, false), degrees);
    }
}

#[test]
fn a_finished_turn_is_one_entry_that_pins_when_asked() {
    let document = document();
    assert!(turn(&document, &["copy:a#0".into()], 0.0, true).is_empty());
    let mutations = turn(&document, &["copy:a#1".into()], 90.0, true);
    assert_eq!(mutations.len(), 1);
    let next = applied(&document, &mutations);
    let found = next.placements.iter().find(|placement| placement.key().to_string() == "a#1").unwrap();
    assert_eq!((found.pose.angle, found.pinned), (90.0, true));
}

#[test]
fn a_dropped_part_places_its_first_unplaced_copy_under_the_pointer() {
    let document = document();
    let drop = &fixture()["drop"];
    let at = [drop["at"][0].as_f64().unwrap(), drop["at"][1].as_f64().unwrap()];
    let part = drop["part"].as_str().unwrap();
    let next = applied(&document, &place_part(&document, &scene::sheets(&document), part, at, true, false));
    let found = next.placements.iter().find(|placement| placement.key().to_string() == drop["key"].as_str().unwrap()).expect("placed");
    for (actual, expected) in [found.pose.x, found.pose.y, found.pose.angle].into_iter().zip(drop["pose"].as_array().unwrap()) {
        assert!((actual - expected.as_f64().unwrap()).abs() < 1e-9, "{:?}", found.pose);
    }
    assert!(found.pinned);
    assert!(place_part(&next, &scene::sheets(&next), part, at, true, false).is_empty(), "no copy is left");
}

#[test]
fn a_dropped_part_follows_the_grain_when_it_may_turn() {
    let part = |orientation, grain| Nest2dPart { orientation, grain_degrees: grain, ..Default::default() };
    let stock = |grain| Nest2dStock { grain_degrees: grain, ..Default::default() };
    let step = |degrees| Nest2dOrientation::Step(Nest2dStepOrientation { degrees });
    let list = |degrees: &[f64]| Nest2dOrientation::List(Nest2dListOrientation { degrees: degrees.to_vec() });
    for (part, stock, expected) in [
        (part(step(90.0), Some(90.0)), stock(Some(0.0)), 90.0),
        (part(step(180.0), Some(0.0)), stock(Some(0.0)), 0.0),
        (part(step(180.0), Some(90.0)), stock(Some(0.0)), 0.0),
        (part(list(&[45.0, 270.0]), Some(90.0)), stock(Some(0.0)), 270.0),
        (part(list(&[45.0, 270.0]), None), stock(Some(0.0)), 45.0),
        (part(Nest2dOrientation::Free, Some(30.0)), stock(Some(0.0)), 150.0),
        (part(Nest2dOrientation::Fixed, Some(90.0)), stock(Some(0.0)), 0.0),
    ] {
        assert!((resting_angle(&part, &stock) - expected).abs() < 1e-9, "{:?}", part.orientation);
    }
}


#[test]
fn dragged_rows_follow_the_committed_pin_and_guard_publication() {
    let case: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🛠️tools/drag-pin-race.json")).unwrap();
    let mut document = document();
    let part = case["part"].as_str().unwrap();
    let copy = case["copy"].as_u64().unwrap() as u32;
    let index = document.placements.iter().position(|row| row.part_id == part && row.copy == copy).unwrap();
    document.placements[index].pose.x = case["authoredX"].as_f64().unwrap();
    for pins in case["pinnedCases"].as_array().unwrap() {
        let authored = pins[1].as_bool().unwrap();
        document.placements[index].pinned = authored;
        let mut held = document.placements[index].clone();
        held.pinned = pins[0].as_bool().unwrap();
        held.pose.x = case["heldX"].as_f64().unwrap();
        let mut rows = vec![held];
        reconcile_drag_rows(&document, &document.placements, &mut rows);
        let held = rows.pop().unwrap();
        assert_eq!(held.pinned, authored);
        let guarded = guarded_moves(&document, vec![held.clone()]);
        let [Nest2dMutation::ChangeCopyStates(batch)] = guarded.as_slice() else { panic!("expected guarded change") };
        let change = test_placement_change(&batch.changes[0]);
        assert_eq!(change.expected.as_ref(), Some(&document.placements[index]));
        assert_eq!(protocol::apply_mutation(&document, &guarded[0]).unwrap().0.placements.iter().find(|row| row.key() == held.key()), Some(&held));
        let mut peer = document.clone();
        peer.placements[index].pose.x = case["peerX"].as_f64().unwrap();
        assert!(protocol::apply_mutation(&peer, &guarded[0]).is_err());
    }
}

#[test]
fn dragging_keeps_peer_pin_edits_and_skips_changed_placements() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🛠️tools/drag-pin-race.json")).unwrap();
    let mut origin = Nest2dPlacement {
        part_id: fixture["part"].as_str().unwrap().into(), copy: fixture["copy"].as_u64().unwrap() as u32, stock_id: "sheet".into(),
        pose: Nest2dPose { x: fixture["authoredX"].as_f64().unwrap(), ..Default::default() }, ..Default::default()
    };
    for case in fixture["originCases"].as_array().unwrap() {
        let expected = if case["origin"] == "none" { Vec::new() } else { vec![origin.clone()] };
        let mut current = origin.clone();
        current.pinned = true;
        let placements = match case["current"].as_str().unwrap() {
            "none" => Vec::new(),
            "authored" => vec![current],
            "held" => { current.pose.x = fixture["heldX"].as_f64().unwrap(); vec![current] }
            "peer" => { current.pose.x = fixture["peerX"].as_f64().unwrap(); vec![current] }
            "otherStockCopy" => { current.stock_copy += 1; vec![current] }
            value => panic!("unknown placement {value}"),
        };
        let document = Nest2dSnapshot { placements, ..Default::default() };
        origin.pinned = false;
        let mut rows = vec![origin.clone()];
        reconcile_drag_rows(&document, &expected, &mut rows);
        assert_eq!(!rows.is_empty(), case["keep"].as_bool().unwrap(), "{}", case["name"]);
        if let Some(row) = rows.first() { assert_eq!(row.pinned, !document.placements.is_empty()); }
    }
}

#[test]
fn dragging_across_sheets_uses_the_grab_pose_and_does_not_drop_in_gaps() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🛠️tools/drag-across-sheets.json")).unwrap();
    let mut document = document();
    document.stock[0].quantity = 2;
    let point = |value: &serde_json::Value| [value[0].as_f64().unwrap(), value[1].as_f64().unwrap()];
    let [width, height] = point(&fixture["sheetSize"]);
    let sheets: Vec<_> = fixture["offsets"].as_array().unwrap().iter().enumerate().map(|(copy, offset)| {
        scene::Sheet { stock: 0, copy: copy as u32, offset: point(offset), local: [0.0, 0.0, width, height] }
    }).collect();
    let grabbed = targets(&document, &[fixture["part"].as_str().unwrap().to_string()]);
    let grab = point(&fixture["grab"]);
    for step in fixture["steps"].as_array().unwrap() {
        let pointer = point(&step["pointer"]);
        for (intent, name) in [(DragIntent::Preview, "preview"), (DragIntent::Drop { pin: true, snap: false }, "drop")] {
            let actual = drag_positions_at(&document, &sheets, &grabbed, grab, pointer, intent);
            let expected = &step[name];
            if expected.is_null() {
                assert!(actual.is_empty(), "{step}");
            } else {
                let [row] = actual.as_slice() else { panic!("expected one row for {step}"); };
                assert_eq!(u64::from(row.stock_copy), expected["copy"].as_u64().unwrap(), "{step}");
                assert_eq!(row.pose.x, expected["x"].as_f64().unwrap(), "{step}");
                assert_eq!(row.pose.y, expected["y"].as_f64().unwrap(), "{step}");
                assert_eq!(row.pinned, name == "drop", "{step}");
            }
        }
    }
}

#[test]
fn group_drag_rejects_all_rows_when_any_peer_moves() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/group-drag-conflict.json")).unwrap();
    let original = document();
    let ids: Vec<_> = fixture["keys"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_string()).collect();
    let grabbed = targets(&original, &ids);
    assert_eq!(grabbed.len(), 2);
    let mut pinned = original.clone();
    pinned.placements.iter_mut().find(|row| row.key() == grabbed[0].key()).unwrap().pinned = !grabbed[0].pinned;
    let mut rows = grabbed.clone();
    reconcile_drag_rows(&pinned, &grabbed, &mut rows);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].pinned, !grabbed[0].pinned);
    let mut conflict = pinned.clone();
    conflict.placements.iter_mut().find(|row| row.key() == grabbed[1].key()).unwrap().pose.x += fixture["peerShift"].as_f64().unwrap();
    let mut rows = grabbed.clone();
    reconcile_drag_rows(&conflict, &grabbed, &mut rows);
    assert!(rows.is_empty());
    let mut waiting = grabbed[0].clone();
    waiting.copy = fixture["solverOnlyCopy"].as_u64().unwrap() as u32;
    let mut rows = vec![grabbed[0].clone(), waiting.clone()];
    reconcile_drag_rows(&original, &grabbed[..1], &mut rows);
    assert_eq!(rows.len(), 2);
    let mut peer = original.clone();
    crate::schema::mutations::support::upsert(&mut peer, waiting);
    let mut rows = vec![grabbed[0].clone(), peer.placements.iter().find(|row| row.copy == fixture["solverOnlyCopy"].as_u64().unwrap() as u32 && row.part_id == grabbed[0].part_id).unwrap().clone()];
    reconcile_drag_rows(&peer, &grabbed[..1], &mut rows);
    assert!(rows.is_empty());
}

fn test_placement_change(change: &crate::mutations::change_copy_states::CopyStateChange) -> crate::mutations::change_placement::ChangePlacement {
    use crate::mutations::change_copy_states::CopyState2d;
    let placed = |state: &CopyState2d| match state { CopyState2d::Placed { placement } => Some(placement.clone()), _ => None };
    crate::mutations::change_placement::ChangePlacement { expected: placed(&change.expected), replacement: placed(&change.replacement) }
}
fn test_placement_changes(batch: &crate::mutations::change_copy_states::ChangeCopyStates) -> crate::mutations::change_placements::ChangePlacements {
    crate::mutations::change_placements::ChangePlacements { changes: batch.changes.iter().map(test_placement_change).collect() }
}

#[test]
fn pinning_a_live_move_freezes_the_displayed_pose_and_guards_the_previous_row() {
    let case: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/live-copy-pin.json")).unwrap();
    let document = document();
    let ids = ["active", "alreadyPinned", "waiting"].map(|key| case[key].as_str().unwrap().to_string());
    let mut visible = document.placements.clone();
    visible[0].pose.x += case["previewDelta"].as_f64().unwrap();
    visible[1].pose.x += case["previewDelta"].as_f64().unwrap();
    let changes = pin_copies(&document, &visible, &ids, true);
    let [Nest2dMutation::ChangeCopyStates(batch)] = changes.as_slice() else { panic!("expected a guarded edit") };
    assert_eq!(batch.changes.len(), 2);
    let next = applied(&document, &changes);
    assert_eq!(next.placements[0], Nest2dPlacement { pinned: true, ..visible[0].clone() });
    assert_eq!(next.placements[1], document.placements[1]);
    assert!(next.waiting_reservations.contains(&parse_instance(&ids[2]).unwrap()));
    let mut peer = document.clone();
    peer.placements[0].pose.x += case["peerDelta"].as_f64().unwrap();
    let (unchanged, messages) = protocol::apply_mutation(&peer, &changes[0]).expect("conflicting event yields no delta");
    assert_eq!(unchanged, peer);
    assert!(!messages.is_empty());
    let released = applied(&next, &pin_copies(&next, &visible, &ids, false));
    assert_eq!(released.placements[0].pose, visible[0].pose);
    assert!(!released.placements[0].pinned);
    assert!(released.waiting_reservations.is_empty());
}

#[test]
fn filling_keeps_reservations_waiting_and_does_not_move_existing_copies() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/fill-reservations.json")).unwrap();
    let key = |name| -> Nest2dInstanceKey {
        semio_framework_pack_json::from_json_str(&fixture[name].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
    };
    let reserved = key("reserved");
    let eligible = key("eligible");
    let mut document = document();
    document.waiting_reservations.push(reserved.clone());
    let mut suggestion = document.placements.iter().find(|row| row.key() == eligible).unwrap().clone();
    suggestion.pose.x = fixture["suggestion"][0].as_f64().unwrap();
    suggestion.pose.y = fixture["suggestion"][1].as_f64().unwrap();
    document.placements.retain(|row| row.key() != eligible);
    let suggestions = std::slice::from_ref(&suggestion);
    let next = applied(&document, &fill_remaining(&document, suggestions).expect("one eligible copy fits"));
    let mut setup = PlanarFillWork::begin(&document, suggestions).unwrap().unwrap();
    for _ in 0..fixture["warmReplayUnits"].as_u64().unwrap() {
        assert!(setup.advance(&mut || true).unwrap().is_none());
    }
    let prepared = setup.advance(&mut || panic!("every warm placement has been replayed")).unwrap().unwrap();
    assert_eq!(prepared.waiting(), 0);
    assert_eq!(applied(&document, &prepared.mutations(&document)), next);
    assert!(next.placements.contains(&Nest2dPlacement { pinned: false, ..suggestion }));
    assert_eq!(next.placements.len(), document.placements.len() + 1);
    assert!(next.placements.iter().any(|row| row.key() == eligible && !row.pinned));
    assert!(document.placements.iter().all(|row| next.placements.contains(row)));
    assert_eq!(next.waiting_reservations, [reserved]);
    let exhausted_inventory = Nest2dSnapshot { stock: Vec::new(), ..next };
    assert!(fill_remaining(&exhausted_inventory, &[]).expect("a reservation alone does not start the engine").is_empty());
}

#[test]
fn fill_events_refuse_changes_to_the_packing_source_and_undo_exactly() {
    let source: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/fill-reservations.json")).unwrap();
    let mut document = document();
    document.placements.retain(|row| row.part_id != "b");
    document.waiting_reservations.push(Nest2dInstanceKey { part_id: "a".into(), copy: 2 });
    let changes = fill_remaining(&document, &[]).unwrap();
    let [operation @ Nest2dMutation::ChangeCopyStates(batch)] = changes.as_slice() else { panic!("expected a guarded fill event") };
    assert!(batch.packing_source.is_some());
    for case in source["packingSourceCases"].as_array().unwrap() {
        let mut peer = document.clone();
        match case["edit"].as_str().unwrap() {
            "placement" => peer.placements[0].pose.x += 1.0,
            "part" => peer.parts[0].quantity += 1,
            "stock" => peer.stock[0].quantity += 1,
            "rules" => peer.rules.spacing += 1.0,
            "reservation" => peer.waiting_reservations.clear(),
            "none" => {}
            _ => panic!("unknown packing source case"),
        }
        let (after, messages) = protocol::apply_mutation(&peer, operation).unwrap();
        if case["accepted"].as_bool().unwrap() {
            assert!(messages.is_empty());
            assert_eq!(after.placements.len(), document.placements.len() + 1);
            let inverse = protocol::ColdMutation::inverse(operation, &peer).unwrap();
            assert_eq!(applied(&after, &inverse), peer);
            let mut later = after;
            let mut restored = peer;
            later.placements[0].pose.x += 1.0;
            restored.placements[0].pose.x += 1.0;
            assert_eq!(applied(&later, &inverse), restored);
        } else {
            assert!(!messages.is_empty());
            assert_eq!(after, peer);
        }
    }
}

#[test]
fn planar_fill_resumes_without_counting_reserved_copies_as_work() {
    let source: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/fill-reservations.json")).unwrap();
    let reserved: Nest2dInstanceKey = semio_framework_pack_json::from_json_str(&source["reserved"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let mut document = document();
    document.placements.retain(|row| row.part_id != "b");
    document.waiting_reservations.push(reserved.clone());
    let mut work = PlanarFillWork::prepare(&document, &[]).unwrap().unwrap();
    assert_eq!(work.waiting(), 1);
    let mut yielded = false;
    for _ in 0..FILL_QUANTA {
        if work.advance(&mut || { yielded = true; true }) { break; }
    }
    assert!(yielded);
    assert_eq!(work.waiting(), 0);
    let normal = fill_remaining(&document, &[]).unwrap();
    let resumed = work.mutations(&document);
    assert_eq!(applied(&document, &normal), applied(&document, &resumed));
    assert_eq!(applied(&document, &resumed).waiting_reservations, [reserved]);
}
