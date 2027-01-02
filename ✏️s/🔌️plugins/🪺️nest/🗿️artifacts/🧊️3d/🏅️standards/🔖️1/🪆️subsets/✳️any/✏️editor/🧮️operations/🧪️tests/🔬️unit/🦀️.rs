//! 🧪️ Rearranging laws on the bundled pallet: one history entry per gesture, pins honoured.

use super::*;

fn document() -> Nest3dSnapshot {
    crate::examples::mixed_carton_pallet::snapshot()
}

#[test]
fn compact_keeps_unmatched_selection_local() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/compact-scope.json")).unwrap();
    let document = document();
    for scope in fixture["scopes"].as_array().unwrap() {
        let ids = serde_json::from_value::<Vec<String>>(scope.clone()).unwrap();
        assert!(compact(&document, &ids).unwrap().is_empty(), "{ids:?}");
    }
}

#[test]
fn a_drop_is_one_move_that_pins() {
    let document = document();
    let changed = drop_by(&document, &document.placements, &["copy:carton-large#0".into()], [0.0, 0.0, 300.0], true, false, 0, None);
    let [Nest3dMutation::MovePlacements(moved)] = changed.as_slice() else { panic!("expected one move") };
    assert_eq!((moved.placements[0].pose.z, moved.placements[0].pinned), (300.0, true));
}

#[test]
fn a_waiting_copy_dropped_into_a_container_gets_a_placement() {
    let document = document();
    let waiting = scene::bodies(&document, &document.placements).into_iter().find(|body| body.staged).expect("a waiting copy");
    let delta = [300.0 - waiting.centre()[0], 200.0 - waiting.centre()[1], 0.0];
    let changed = drop_by(&document, &document.placements, std::slice::from_ref(&waiting.id), delta, false, true, 0, None);
    let [Nest3dMutation::MovePlacements(moved)] = changed.as_slice() else { panic!("expected one move") };
    assert_eq!(moved.placements[0].container_id, "euro-pallet");
}

#[test]
fn compaction_never_moves_a_pin_and_releasing_all_pins_is_one_entry() {
    assert!(compact(&document(), &[]).expect("compiles").is_empty(), "every placement is pinned");
    assert!(matches!(set_all_pinned(&document(), false).as_slice(), [Nest3dMutation::ChangeCopyStates(_)]));
    assert!(clear_unpinned(&document()).is_empty());
}

#[test]
fn a_quarter_turn_keeps_the_centre() {
    let document = document();
    let ids = ["copy:carton-large#0".to_string()];
    let centre = |document: &Nest3dSnapshot| scene::bodies(document, &document.placements).into_iter().find(|body| body.id == ids[0]).expect("placed").centre();
    let changed = turn(&document, &document.placements, &ids, scene::axis_angle([0.0, 0.0, 1.0], std::f64::consts::FRAC_PI_2).expect("axis"), false);
    let [Nest3dMutation::MovePlacements(moved)] = changed.as_slice() else { panic!("expected one move") };
    let mut next = document.clone();
    next.placements[0] = moved.placements[0].clone();
    assert!((0..3).all(|i| (centre(&next)[i] - centre(&document)[i]).abs() < 1e-6));
}

#[test]
fn linked_keyboard_changes_require_complete_verified_geometry() {
    use crate::problem::{LinkedMeshSlot, Nest3dProblem};
    use crate::scene::{ViewerChildMesh, ViewerChildMeshes, axis_angle};
    use crate::schema::snapshot::{Container3d, ContainerShape3d, Part3d, Pose3d, Shape3d};
    let mesh: serde_json::Value = serde_json::from_str(include_str!("../../../../👁️viewer/🖼️scene/🧪️tests/🧫️fixtures/linked-mesh-report.json")).unwrap();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/linked-drag.json")).unwrap();
    let child = semio_framework_pack_json::from_json_str(r#"{"childId":"mesh","target":{"artifactId":"mesh","dialect":{"artifactKind":"s.stdio.semio","standard":"v1","subset":"mesh"}}}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let mut document = Nest3dSnapshot { parts: vec![Part3d { id: "part".into(), quantity: 2, shape: Shape3d::MeshChild { child }, ..Default::default() }], containers: vec![Container3d { id: "target".into(), quantity: 1, shape: ContainerShape3d::Box { width: 20.0, depth: 20.0, height: 20.0 }, ..Default::default() }], placements: vec![Placement3d { part_id: "part".into(), container_id: "target".into(), pose: Pose3d { x: 1.0, y: 1.0, z: 1.0, ..Default::default() }, ..Default::default() }], ..Default::default() };
    document.rules.gravity = false;
    let positions: Vec<f64> = serde_json::from_value(mesh["positions"].clone()).unwrap(); let indices: Vec<u32> = serde_json::from_value(mesh["indices"].clone()).unwrap();
    let problem = Nest3dProblem::with_linked_meshes(&document, |slot, _| match slot { LinkedMeshSlot::Part => Some((positions.as_slice(), indices.as_slice())), _ => None }).unwrap();
    let selection = vec!["copy:part#0".into()];
    let delta = fixture["deltaX"].as_f64().unwrap();
    let moved = shift_rows(&document.placements, &selection, [delta, 0.0, 0.0]);
    let result = verified_changes_with_problem(&document, &document.placements, &selection, &problem, moved.clone()).unwrap();
    let [Nest3dMutation::ChangePlacements(batch)] = result.as_slice() else { panic!("expected guarded batch") };
    assert_eq!(batch.changes[0].replacement.as_ref().unwrap().pose.x, fixture["expectedX"].as_f64().unwrap());
    assert!(verified_linked_changes(&document, &document.placements, &selection, &semio_plugin::ChildContentView::EMPTY, moved.clone()).is_err());
    let mut peer = document.clone();
    let mut other = peer.placements[0].clone(); other.copy = 1; other.pose.x = fixture["expectedX"].as_f64().unwrap(); peer.placements.push(other);
    assert!(verified_changes_with_problem(&peer, &document.placements, &selection, &problem, moved).is_err());
    assert!(verified_changes_with_problem(&document, &document.placements, &selection, &problem, shift_rows(&document.placements, &selection, [100.0, 0.0, 0.0])).is_err());
    let missing = vec!["copy:part#0".into(), "copy:part#1".into()];
    assert!(verified_changes_with_problem(&document, &document.placements, &missing, &problem, shift_rows(&document.placements, &missing, [delta, 0.0, 0.0])).is_err());
    let mut children = ViewerChildMeshes::default(); children.parts.insert("part".into(), ViewerChildMesh { revision: [1; 32], positions, indices });
    let turn = turn_with_children(&document, &document.placements, &selection, axis_angle([0.0, 0.0, 1.0], std::f64::consts::FRAC_PI_2).unwrap(), false, &children);
    let [Nest3dMutation::MovePlacements(rotated)] = turn.as_slice() else { panic!("expected a quarter turn") };
    assert!((rotated.placements[0].pose.x - fixture["quarterTurnOrigin"][0].as_f64().unwrap()).abs() < 1e-8);
    assert!((rotated.placements[0].pose.y - fixture["quarterTurnOrigin"][1].as_f64().unwrap()).abs() < 1e-8);
    assert!(verified_changes_with_problem(&document, &document.placements, &selection, &problem, turn).is_ok());
}

#[test]
fn pin_a_live_spatial_pose_only_when_it_fits_the_committed_layout() {
    use crate::schema::snapshot::{Container3d, Part3d, Pose3d};

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/spatial-preview-pin.json")).unwrap();
    let piece_width = fixture["pieceWidth"].as_f64().unwrap();
    let container_width = fixture["containerWidth"].as_f64().unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let rows = |name: &str| -> Vec<Placement3d> {
            case[name].as_array().unwrap().iter().enumerate().filter_map(|(copy, x)| {
                Some(Placement3d {
                    part_id: "piece".into(), copy: copy as u32, container_id: "bin".into(),
                    pose: Pose3d { x: x.as_f64()?, ..Default::default() }, ..Default::default()
                })
            }).collect()
        };
        let mut document = Nest3dSnapshot {
            parts: vec![Part3d { id: "piece".into(), quantity: 3, shape: Shape3d::Box { width: piece_width, depth: piece_width, height: piece_width }, ..Default::default() }],
            containers: vec![Container3d { id: "bin".into(), quantity: 1, shape: ContainerShape3d::Box { width: container_width, depth: 20.0, height: 20.0 }, ..Default::default() }],
            placements: rows("head"), ..Default::default()
        };
        document.rules.gravity = false;
        let copy = case["copy"].as_u64().unwrap() as u32;
        let found = verified_pin_copies(&document, &rows("preview"), &[format!("copy:piece#{copy}")], None);
        if case["accepted"].as_bool().unwrap() {
            let mutations = found.unwrap();
            let [Nest3dMutation::ChangeCopyStates(batch)] = mutations.as_slice() else { panic!("expected guarded pin") };
            assert_eq!(batch.packing_source.as_deref(), Some(crate::schema::snapshot::packing_source(&document).as_str()));
            let CopyState3d::Placed { placement } = &batch.changes[0].replacement else { panic!("expected placement") };
            assert!(placement.pinned);
            assert_eq!(placement.pose.x, case["preview"][copy as usize].as_f64().unwrap());
        } else {
            assert!(found.is_err());
        }
    }
}

#[test]
fn pin_and_unpin_a_mixed_selection_preserve_exact_inventory_guards() {
    let mut document = document();
    document.placements[0].pinned = false;
    let selected = scene::bodies(&document, &document.placements);
    let waiting = selected.iter().find(|body| body.staged).expect("waiting copy");
    let placed = selected.iter().find(|body| body.row.placement_key() == document.placements[0].placement_key()).expect("placed copy");
    let ids = [waiting.id.clone(), placed.id.clone()];
    let mutations = pin_copies(&document, &document.placements, &ids, true);
    let [Nest3dMutation::ChangeCopyStates(batch)] = mutations.as_slice() else { panic!("expected one atomic edit") };
    assert_eq!(batch.changes.len(), 2);
    assert!(batch.changes.iter().any(|change| matches!((&change.expected, &change.replacement), (CopyState3d::Waiting, CopyState3d::Reserved))));
    assert!(batch.changes.iter().any(|change| matches!((&change.expected, &change.replacement), (CopyState3d::Placed { .. }, CopyState3d::Placed { placement }) if placement.pinned)));

    let apply = |head: &Nest3dSnapshot, operation: &Nest3dMutation| {
        use semio_os_kernel::ColdMutation as _;
        semio_os_kernel::apply_diff_cold(operation.diff(head).diff(), head).unwrap()
    };
    let pinned = apply(&document, &mutations[0]);
    assert!(pinned.is_waiting_reserved(&waiting.row.placement_key()));
    let changes = pin_copies(&pinned, &pinned.placements, &ids, false);
    assert_eq!(apply(&pinned, &changes[0]), document);
    let mut changed = document.clone();
    changed.parts.iter_mut().find(|part| part.id == waiting.row.part_id).unwrap().quantity += 1;
    assert_eq!(apply(&changed, &mutations[0]), changed);
}

#[test]
fn dropping_a_reserved_copy_consumes_the_pin_and_undo_restores_it() {
    use semio_os_kernel::ColdMutation as _;
    let mut document = document();
    let waiting = scene::bodies(&document, &document.placements).into_iter().find(|body| body.staged).expect("a waiting copy");
    let key = waiting.row.placement_key();
    document.waiting_reservations.push(key.clone());
    let delta = [300.0 - waiting.centre()[0], 200.0 - waiting.centre()[1], 0.0];
    let changed = drop_by(&document, &document.placements, std::slice::from_ref(&waiting.id), delta, false, true, 0, None);
    let guarded = guard_changes(&document, changed, std::slice::from_ref(&key));
    let [Nest3dMutation::ChangeCopyStates(batch)] = guarded.as_slice() else { panic!("expected an atomic drop") };
    assert!(matches!((&batch.changes[0].expected, &batch.changes[0].replacement),
        (CopyState3d::Reserved, CopyState3d::Placed { placement }) if placement.pinned));
    let inverse = crate::schema::mutations::inverse_nest3d_mutation(&document, &guarded[0]).unwrap();
    let next = semio_os_kernel::apply_diff_cold(guarded[0].diff(&document).diff(), &document).unwrap();
    assert!(!next.is_waiting_reserved(&key));
    assert_eq!(semio_os_kernel::apply_diff_cold(inverse[0].diff(&next).diff(), &next).unwrap(), document);
}

#[test]
fn fill_remaining_respects_waiting_reservations() {
    use crate::schema::snapshot::{Container3d, ContainerShape3d, Part3d, PlacementKey, Shape3d};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/spatial-fill-reservations.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let quantity = case["quantity"].as_u64().unwrap() as u32;
        let key = |n: &serde_json::Value| PlacementKey { part_id: "p".into(), copy: n.as_u64().unwrap() as u32 };
        let row = |n: &serde_json::Value| Placement3d { part_id: "p".into(), copy: n.as_u64().unwrap() as u32, container_id: "bin".into(), ..Default::default() };
        let document = Nest3dSnapshot { parts: vec![Part3d { id: "p".into(), quantity, shape: Shape3d::Box { width: 10.0, depth: 10.0, height: 10.0 }, ..Default::default() }], containers: vec![Container3d { id: "bin".into(), quantity: 1, shape: ContainerShape3d::Box { width: 100.0, depth: 100.0, height: 100.0 }, ..Default::default() }], placements: case["placed"].as_array().unwrap().iter().map(row).collect(), waiting_reservations: case["reserved"].as_array().unwrap().iter().map(key).collect(), ..Default::default() };
        let edits = fill_remaining(&document, &[], None).unwrap();
        let added: Vec<u32> = edits.iter().flat_map(|edit| match edit {
            Nest3dMutation::ChangeCopyStates(op) => op.changes.iter().map(|change| {
                assert!(matches!(change.expected, CopyState3d::Waiting));
                assert!(matches!(&change.replacement, CopyState3d::Placed { placement } if !placement.pinned));
                change.key.copy
            }).collect::<Vec<_>>(),
            _ => panic!("expected guarded fill"),
        }).collect();
        let expected: Vec<u32> = case["added"].as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as u32).collect();
        assert_eq!(added, expected, "{}", case["name"]);
    }
}

#[test]
fn filling_against_captured_linked_parts_publishes_a_guarded_waiting_transition() {
    use crate::problem::{LinkedMeshSlot, Nest3dProblem};
    use crate::schema::snapshot::{Container3d, ContainerShape3d, Part3d, Shape3d};
    use semio_os_kernel::ColdMutation as _;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../👁️viewer/🖼️scene/🧪️tests/🧫️fixtures/linked-mesh-report.json")).unwrap();
    let positions: Vec<f64> = serde_json::from_value(fixture["positions"].clone()).unwrap();
    let indices: Vec<u32> = serde_json::from_value(fixture["indices"].clone()).unwrap();
    let child = semio_framework_pack_json::from_json_str(r#"{"childId":"mesh","target":{"artifactId":"mesh","dialect":{"artifactKind":"s.stdio.semio","standard":"v1","subset":"mesh"}}}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let waiting = PlacementKey { part_id: "part".into(), copy: 0 };
    let reserved = PlacementKey { copy: 1, ..waiting.clone() };
    let mut document = Nest3dSnapshot {
        parts: vec![Part3d { id: waiting.part_id.clone(), quantity: 2, shape: Shape3d::MeshChild { child }, ..Default::default() }],
        containers: vec![Container3d { id: "target".into(), quantity: 1, shape: ContainerShape3d::Box { width: 20.0, depth: 20.0, height: 20.0 }, ..Default::default() }],
        waiting_reservations: vec![reserved.clone()],
        ..Default::default()
    };
    document.rules.gravity = false;
    let compile = || Nest3dProblem::with_linked_meshes(&document, |slot, id| {
        (slot == LinkedMeshSlot::Part && id == "part").then_some((positions.as_slice(), indices.as_slice()))
    });
    let changes = fill_remaining_from(&document, &[], compile).unwrap();
    let [Nest3dMutation::ChangeCopyStates(batch)] = changes.as_slice() else { panic!("expected one atomic fill") };
    assert_eq!(batch.changes.len(), 1);
    assert_eq!(batch.changes[0].key, waiting);
    let next = semio_os_kernel::apply_diff_cold(changes[0].diff(&document).diff(), &document).unwrap();
    assert_eq!(next.waiting_reservations, [reserved]);
    assert!(compile().unwrap().verify(&next.placements).is_empty());
    let mut peer = document.clone();
    peer.waiting_reservations.insert(0, waiting);
    let rejected = semio_os_kernel::apply_diff_cold(changes[0].diff(&peer).diff(), &peer).unwrap();
    assert_eq!(rejected, peer);
}

#[test]
fn fill_uses_compatible_best_rows_without_displacing_committed_stock() {
    use crate::schema::snapshot::{Container3d, ContainerShape3d, Part3d, PlacementKey, Pose3d, Shape3d};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/spatial-fill-reservations.json")).unwrap();
    let case = &fixture["preview"];
    let rows = |source: &serde_json::Value| Placement3d {
        part_id: "p".into(), container_id: "bin".into(), copy: source["copy"].as_u64().unwrap() as u32,
        pose: Pose3d { x: source["x"].as_f64().unwrap(), y: 5.0, z: 5.0, ..Default::default() }, ..Default::default()
    };
    let committed = rows(&case["committed"]);
    let suggested: Vec<_> = case["suggestions"].as_array().unwrap().iter().map(rows).collect();
    let expected: Vec<_> = case["accepted"].as_array().unwrap().iter().map(rows).collect();
    let mut document = Nest3dSnapshot {
        parts: vec![Part3d { id: "p".into(), quantity: case["quantity"].as_u64().unwrap() as u32, shape: Shape3d::Box { width: 10.0, depth: 10.0, height: 10.0 }, ..Default::default() }],
        containers: vec![Container3d { id: "bin".into(), quantity: 1, shape: ContainerShape3d::Box { width: 100.0, depth: 100.0, height: 100.0 }, ..Default::default() }],
        placements: vec![committed],
        waiting_reservations: vec![PlacementKey { part_id: "p".into(), copy: case["reserved"].as_u64().unwrap() as u32 }],
        ..Default::default()
    };
    document.rules.gravity = false;
    document.rules.work_limit = Some(0);
    let edits = fill_remaining(&document, &suggested, None).unwrap();
    let [Nest3dMutation::ChangeCopyStates(batch)] = edits.as_slice() else { panic!("expected one atomic fill") };
    let added: Vec<_> = batch.changes.iter().map(|change| match &change.replacement {
        CopyState3d::Placed { placement } if change.expected == CopyState3d::Waiting => placement.clone(),
        _ => panic!("expected waiting to placed"),
    }).collect();
    assert_eq!(added, expected);
    let mut final_rows = document.placements.clone();
    final_rows.extend(added);
    assert!(Nest3dProblem::new(&document).unwrap().verify(&final_rows).is_empty());
}

#[test]
fn retained_spatial_fill_prepares_across_multiple_turns() {
    use crate::schema::snapshot::{Container3d, ContainerShape3d, Part3d, Shape3d};
    let mut document = Nest3dSnapshot {
        parts: vec![Part3d { id: "p".into(), quantity: 3, shape: Shape3d::Box { width: 10.0, depth: 10.0, height: 10.0 }, ..Default::default() }],
        containers: vec![Container3d { id: "bin".into(), quantity: 1, shape: ContainerShape3d::Box { width: 100.0, depth: 100.0, height: 100.0 }, ..Default::default() }],
        ..Default::default()
    };
    document.rules.gravity = false;
    let mut work = SpatialFillWork::prepare_retained(&document, &[], || Nest3dProblem::new(&document)).unwrap().unwrap();
    assert!(work.preparing());
    let mut turns = 0;
    while work.preparing() {
        assert!(!work.advance(&mut || true));
        turns += 1;
    }
    assert!(turns > 1);
    while !work.advance(&mut || true) { turns += 1; assert!(turns < 10000); }
    let edits = work.mutations(&document);
    assert_eq!(edits.len(), 1);
}

#[test]
fn spatial_fill_work_yields_and_resumes_with_the_same_changes() {
    use crate::schema::snapshot::{Container3d, ContainerShape3d, Part3d, Shape3d};
    let mut document = Nest3dSnapshot {
        parts: vec![Part3d { id: "p".into(), quantity: 3, shape: Shape3d::Box { width: 10.0, depth: 10.0, height: 10.0 }, ..Default::default() }],
        containers: vec![Container3d { id: "bin".into(), quantity: 1, shape: ContainerShape3d::Box { width: 100.0, depth: 100.0, height: 100.0 }, ..Default::default() }],
        waiting_reservations: vec![PlacementKey { part_id: "p".into(), copy: 2 }],
        ..Default::default()
    };
    document.rules.gravity = false;
    let mut work = SpatialFillWork::prepare(&document, &[], || Nest3dProblem::new(&document)).unwrap().unwrap();
    assert_eq!(work.waiting(), 2);
    let mut checkpoints = 0;
    for _ in 0..FILL_QUANTA {
        if work.advance(&mut || { checkpoints += 1; true }) { break; }
    }
    assert!(checkpoints > 1);
    assert_eq!(work.waiting(), 0);
    let apply = |mutations: Vec<Nest3dMutation>| {
        use semio_os_kernel::ColdMutation as _;
        let [mutation] = mutations.as_slice() else { panic!("expected one atomic fill") };
        semio_os_kernel::apply_diff_cold(mutation.diff(&document).diff(), &document).unwrap()
    };
    let stepped = apply(work.mutations(&document));
    let uninterrupted = apply(fill_remaining(&document, &[], None).unwrap());
    assert_eq!(stepped, uninterrupted);
    assert_eq!(stepped.placements.len(), 2);
    assert_eq!(document.placements.len(), 0);
}

#[test]
fn a_waiting_copy_dropped_on_a_revealed_target_uses_that_physical_copy() {
    let mut document = document();
    let container = document.containers.first_mut().unwrap();
    container.quantity = 5;
    let id = container.id.clone();
    let target = scene::target_copy_id(&id, 4);
    let bins = scene::bins_for_reveal(&document, &document.placements, None, Some(&target));
    let bin = bins.iter().find(|bin| bin.container_id == id && bin.copy == 4).unwrap();
    let waiting = scene::bodies(&document, &document.placements).into_iter().find(|body| body.staged).unwrap();
    let delta = [(bin.min[0] + bin.max[0]) / 2.0 - waiting.centre()[0], (bin.min[1] + bin.max[1]) / 2.0 - waiting.centre()[1], 0.0];
    let changed = drop_by(&document, &document.placements, std::slice::from_ref(&waiting.id), delta, false, true, 0, Some(&target));
    let [Nest3dMutation::MovePlacements(moved)] = changed.as_slice() else { panic!("expected one move") };
    assert_eq!((&moved.placements[0].container_id, moved.placements[0].container_copy), (&id, 4));
}
