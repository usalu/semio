use super::*;
use semio_framework_tool_machine::{GesturePhase, GestureTool, ToolAbortReason, ToolStep};
use semio_framework_value::FromValue;

#[test]
fn target_resize_matches_shared_vectors_and_rejects_invalid_size() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🎭️modes/✏️edit/🛠️tools/🪺️nest/🧪️tests/🧫️fixtures/🔣️target-resize.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let values = |key: &str| case[key].as_array().unwrap().iter().map(|value| value.as_f64().unwrap()).collect::<Vec<_>>();
        let size = values("size");
        let delta = values("delta");
        let expected = values("expected");
        let shape = if case["kind"] == "box" { ContainerShape3d::Box { width: size[0], depth: size[1], height: size[2] } } else { ContainerShape3d::Cylinder { radius: size[0], height: size[1] } };
        let shape = resized_target(&shape, [delta[0], delta[1], delta[2]]).unwrap();
        let actual = match shape { ContainerShape3d::Box { width, depth, height } => vec![width, depth, height], ContainerShape3d::Cylinder { radius, height } => vec![radius, height], _ => unreachable!() };
        assert!(actual.iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-9));
    }
    let shape = resized_target(&ContainerShape3d::Box { width: 10.0, depth: 10.0, height: 10.0 }, [-0.02, 0.0, 0.0]).unwrap();
    assert!(Container3d { id: "target".into(), shape, ..Container3d::default() }.validate().is_err());
}

#[test]
fn staged_origin_keeps_its_guard_after_a_peer_places_the_copy() {
    use crate::schema::{mutations::move_placements::MovePlacements, snapshot::Placement3d};
    let staged = Placement3d { part_id: "a".into(), copy: 1, ..Default::default() };
    let origin = MovePlacements { placements: vec![staged.clone()] };
    let mut placed = staged;
    placed.container_id = "bin".into();
    let leaf = Nest3dMutation::MovePlacements(MovePlacements { placements: vec![placed.clone()] });
    let document = Nest3dSnapshot { placements: vec![placed.clone()], ..Default::default() };
    let guarded = operations::guard_changes(&document, vec![leaf], &staged_placement_keys(&origin));
    let [Nest3dMutation::ChangePlacements(batch)] = guarded.as_slice() else { panic!("expected a guard") };
    assert_eq!(batch.changes[0].expected, None);
    assert_eq!(batch.changes[0].replacement.as_ref(), Some(&placed));
}

#[test]
fn drag_baseline_allows_only_pin_changes_for_entire_group() {
    use crate::schema::snapshot::Placement3d;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/drag-peer-baseline.json")).unwrap();
    let row = |v: &serde_json::Value| Placement3d { part_id: v["id"].as_str().unwrap().into(), copy: v["copy"].as_u64().unwrap() as u32, container_id: v["target"].as_str().unwrap().into(), pose: crate::schema::snapshot::Pose3d { x: v["x"].as_f64().unwrap(), ..Default::default() }, pinned: v["pinned"].as_bool().unwrap(), ..Default::default() };
    let prior = Nest3dSnapshot { placements: fixture["baseline"].as_array().unwrap().iter().map(&row).collect(), ..Default::default() };
    let grabbed = MovePlacements { placements: fixture["selected"].as_array().unwrap().iter().map(|v| Placement3d { part_id: v["id"].as_str().unwrap().into(), copy: v["copy"].as_u64().unwrap() as u32, ..Default::default() }).collect() };
    let baseline = placement_baseline_source(&grabbed, &prior);
    for case in fixture["cases"].as_array().unwrap() {
        let document = Nest3dSnapshot { placements: case["rows"].as_array().unwrap().iter().map(&row).collect(), ..Default::default() };
        assert_eq!(placement_baseline_matches(&grabbed, &baseline, &document), case["accepted"].as_bool().unwrap(), "{}", case["name"]);
    }
}

#[test]
fn peer_reservation_change_invalidates_an_open_drag() {
    let waiting = crate::schema::snapshot::Placement3d { part_id: "part".into(), ..Default::default() };
    let key = waiting.placement_key();
    let grabbed = MovePlacements { placements: vec![waiting] };
    let mut document = Nest3dSnapshot::default();
    let available = placement_baseline_source(&grabbed, &document);
    document.waiting_reservations.push(key);
    assert!(!placement_baseline_matches(&grabbed, &available, &document));
    let reserved = placement_baseline_source(&grabbed, &document);
    document.waiting_reservations.clear();
    assert!(!placement_baseline_matches(&grabbed, &reserved, &document));
}

#[test]
fn peer_shape_changes_fence_spatial_drops_but_metadata_changes_do_not() {
    use crate::schema::snapshot::{Part3d, Placement3d, Shape3d};
    let row = Placement3d { part_id: "part".into(), container_id: "target".into(), ..Default::default() };
    let grabbed = MovePlacements { placements: vec![row] };
    let mut document = Nest3dSnapshot {
        parts: vec![Part3d { id: "part".into(), quantity: 1, ..Default::default() }],
        containers: vec![Container3d { id: "target".into(), quantity: 1, ..Default::default() }],
        ..Default::default()
    };
    let source = placement_geometry_source(&grabbed, &document);
    document.parts[0].quantity += 1;
    document.containers[0].cost += 2.0;
    assert_eq!(source, placement_geometry_source(&grabbed, &document));
    document.parts[0].shape = Shape3d::Box { width: 10.0, depth: 20.0, height: 30.0 };
    assert_ne!(source, placement_geometry_source(&grabbed, &document));
    document.parts[0].shape = Shape3d::default();
    document.containers[0].shape = ContainerShape3d::Cylinder { radius: 5.0, height: 20.0 };
    assert_ne!(source, placement_geometry_source(&grabbed, &document));
}

#[test]
fn linked_part_drag_keeps_captured_geometry_through_retained_tool() {
    use crate::scene::{ViewerChildMesh, ViewerChildMeshes};
    use crate::schema::snapshot::{Part3d, Placement3d, Pose3d};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../👁️viewer/🖼️scene/🧪️tests/🧫️fixtures/linked-mesh-report.json")).unwrap();
    let drag: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/linked-drag.json")).unwrap();
    let child = || semio_framework_pack_json::from_json_str(r#"{"childId":"mesh","target":{"artifactId":"mesh","dialect":{"artifactKind":"s.stdio.semio","standard":"v1","subset":"mesh"}}}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let positions: Vec<f64> = serde_json::from_value(fixture["positions"].clone()).unwrap();
    let indices: Vec<u32> = serde_json::from_value(fixture["indices"].clone()).unwrap();
    let mut document = Nest3dSnapshot { parts: vec![Part3d { id: "part".into(), quantity: 2, shape: Shape3d::MeshChild { child: child() }, ..Default::default() }], containers: vec![Container3d { id: "target".into(), quantity: 1, shape: ContainerShape3d::Box { width: 20.0, depth: 20.0, height: 20.0 }, ..Default::default() }], placements: vec![Placement3d { part_id: "part".into(), container_id: "target".into(), pose: Pose3d { x: drag["placedX"].as_f64().unwrap(), y: 1.0, z: 1.0, ..Default::default() }, ..Default::default() }], ..Default::default() };
    document.rules.gravity = false;
    let mut children = ViewerChildMeshes::default(); children.parts.insert("part".into(), ViewerChildMesh { revision: [1; 32], positions: positions.clone(), indices: indices.clone() });
    let keys = vec!["copy:part#0".into()];
    let bodies = operations::chosen_with_children(&document, &document.placements, &keys, 0, &children);
    assert_eq!(bodies.len(), 1);
    let expected: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/linked-drag-projection.json")).unwrap();
    let vector = |key: &str| -> [f64; 3] { serde_json::from_value(expected[key].clone()).unwrap() };
    let projection: Vec<_> = bodies.iter().map(|body| DragBodyProjection { offset: body.offset, min: body.min, max: body.max, staged: body.staged }).collect();
    assert_eq!((projection[0].offset, projection[0].min, projection[0].max), (vector("offset"), vector("min"), vector("max")));
    let grabbed = MovePlacements { placements: bodies.into_iter().map(|body| body.row).collect() };
    let baseline = placement_baseline_source(&grabbed, &document);
    let origin = DragOrigin::Placements { placements: grabbed.clone(), baseline, geometry_source: placement_geometry_source(&grabbed, &document), child_identity: Some(42), child_references: Some(linked_reference_source(&document)), projection: Some(projection.clone()) };
    let delta = [drag["deltaX"].as_f64().unwrap(), 0.0, 0.0];
    let changes = operations::drop_from_with_children(&document, &document.placements, &keys, delta, false, false, &grabbed.placements, &children, None, None);
    let projected = projected_bodies(&document, &document.placements, &grabbed.placements, &projection).unwrap();
    assert_eq!(operations::drop_projected(&document, &document.placements, projected.clone(), delta, false, false, &grabbed.placements, &ViewerChildMeshes::default(), None, None), changes);
    let by = axis_angle([0.0, 0.0, 1.0], std::f64::consts::FRAC_PI_2).unwrap();
    assert_eq!(operations::turn_projected(projected, by, true), operations::turn_with_children(&document, &document.placements, &keys, by, true, &children));
    let mut shifted = document.clone();
    shifted.containers.insert(0, Container3d { id: "earlier".into(), quantity: 1, shape: ContainerShape3d::Box { width: 30.0, depth: 20.0, height: 20.0 }, ..Default::default() });
    assert!(projected_bodies(&shifted, &shifted.placements, &grabbed.placements, &projection).is_none());
    assert!(!operations::drop_from_with_children(&shifted, &shifted.placements, &keys, delta, false, false, &grabbed.placements, &children, None, None).is_empty());
    let [leaf] = changes.as_slice() else { panic!("expected linked move") };
    let mut tool = DragTool::start("translateSelection", "actor", "").unwrap();
    assert!(matches!(tool.send(GesturePhase::Stream, Some((origin.clone(), leaf.clone()))).unwrap(), ToolStep::Open));
    let state = tool.persist().unwrap();
    assert_eq!(DragOrigin::from_value(state.context.clone()).unwrap(), origin);
    let mut resumed = DragTool::resume(&state).unwrap();
    let ToolStep::Committed(_, leaves) = resumed.send(GesturePhase::Commit, None).unwrap() else { panic!("expected commit") };
    let guarded = operations::guard_changes(&document, leaves, &[]);
    let [Nest3dMutation::ChangePlacements(batch)] = guarded.as_slice() else { panic!("expected one guarded batch") };
    assert_eq!(batch.changes[0].replacement.as_ref().unwrap().pose.x, drag["expectedX"].as_f64().unwrap());
    assert_eq!(batch.changes[0].expected.as_ref(), Some(&document.placements[0]));
    let problem = crate::problem::Nest3dProblem::with_linked_meshes(&document, |slot, _| match slot { crate::problem::LinkedMeshSlot::Part => Some((positions.as_slice(), indices.as_slice())), _ => None }).unwrap();
    assert!(problem.verify(&[batch.changes[0].replacement.clone().unwrap()]).is_empty());
    let waiting_keys = vec!["copy:part#1".into()];
    let waiting = operations::chosen_with_children(&document, &document.placements, &waiting_keys, 0, &children);
    assert_eq!(waiting.len(), 1); assert!(waiting[0].staged);
    let waiting_projection = vec![DragBodyProjection { offset: waiting[0].offset, min: waiting[0].min, max: waiting[0].max, staged: true }];
    let waiting_rows = vec![waiting[0].row.clone()];
    let waiting_fast = projected_bodies(&document, &document.placements, &waiting_rows, &waiting_projection).unwrap();
    let centre = waiting[0].centre();
    let delta = [0, 1, 2].map(|i| drag["waitingCentre"][i].as_f64().unwrap() - centre[i]);
    let placed = operations::drop_from_with_children(&document, &document.placements, &waiting_keys, delta, false, false, &[], &children, None, None);
    assert_eq!(operations::drop_projected(&document, &document.placements, waiting_fast, delta, false, false, &waiting_rows, &ViewerChildMeshes::default(), None, None), placed);
    let [Nest3dMutation::MovePlacements(moved)] = placed.as_slice() else { panic!("expected waiting copy drop") };
    assert_eq!(moved.placements[0].container_id, drag["target"].as_str().unwrap());
    let guarded = operations::guard_changes(&document, placed, &[waiting[0].row.placement_key()]);
    let [Nest3dMutation::ChangePlacements(batch)] = guarded.as_slice() else { panic!("expected guarded waiting placement") };
    assert!(batch.changes[0].expected.is_none());
    let missing = ViewerChildMeshes::default();
    assert!(operations::chosen_with_children(&document, &document.placements, &keys, 0, &missing).is_empty());
}

#[test]
fn target_drag_streams_from_origin_and_commits_or_cancels() {
    let container = Container3d { id: "target".into(), shape: ContainerShape3d::Box { width: 100.0, depth: 80.0, height: 60.0 }, ..Container3d::default() };
    let origin = DragOrigin::target(&container, None).unwrap();
    let document = Nest3dSnapshot { containers: vec![container], ..Default::default() };
    let leaf = origin.target_leaf(&document, [0.02, 0.0, 0.0], None, true).unwrap();
    let mut tool = DragTool::start("translateSelection", "actor", "").unwrap();
    assert!(matches!(tool.send(GesturePhase::Stream, Some((origin.clone(), leaf.clone()))).unwrap(), ToolStep::Open));
    let state = tool.persist().unwrap();
    assert_eq!(DragOrigin::from_value(state.context.clone()).unwrap(), origin);
    let mut committed = DragTool::resume(&state).unwrap();
    let ToolStep::Committed(_, leaves) = committed.send(GesturePhase::Commit, None).unwrap() else { panic!("expected one target edit") };
    assert_eq!(leaves, vec![leaf]);
    let mut cancelled = DragTool::resume(&state).unwrap();
    cancelled.abort(ToolAbortReason::Tool);
    assert!(cancelled.persist().is_none());
}

#[test]
fn mesh_target_drag_holds_a_compact_absolute_edit() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🔨️modules/🧮️problem/🧪️tests/🧫️fixtures/mesh-scale.json")).unwrap();
    let authored: Vec<f64> = serde_json::from_value(fixture["positions"].clone()).unwrap();
    let indices: Vec<u32> = serde_json::from_value(fixture["indices"].clone()).unwrap();
    let expected: [f64; 3] = serde_json::from_value(fixture["scale"].clone()).unwrap();
    let positions = authored.repeat(4096);
    let source_id = crate::schema::snapshot::mesh_source_id(&positions, &indices);
    let shape = ContainerShape3d::Mesh { positions, indices, source_id, scale: [1.0; 3] };
    let container = Container3d { id: "target".into(), shape, ..Container3d::default() };
    let origin = DragOrigin::target(&container, None).unwrap();
    let mut document = Nest3dSnapshot { containers: vec![container], ..Default::default() };
    let initial = origin.target_leaf(&document, [0.0; 3], None, true).unwrap();
    assert!(!target_edit_changes_shape(&initial));
    assert!(origin.target_leaf(&document, [-2.0 * UNIT, 0.0, 0.0], None, true).is_none());
    let leaf = origin.target_leaf(&document, [2.0, 6.0, -2.0].map(|delta| delta * UNIT), None, true).unwrap();
    let Nest3dMutation::ScaleMeshContainer(change) = &leaf else { panic!("expected a compact mesh edit") };
    assert_eq!(change.expected_scale, [1.0; 3]);
    assert_eq!(change.scale, expected);
    let mut tool = DragTool::start("translateSelection", "actor", "").unwrap();
    assert!(matches!(tool.send(GesturePhase::Stream, Some((origin.clone(), initial))).unwrap(), ToolStep::Open));
    let mut tool = DragTool::resume(&tool.persist().unwrap()).unwrap();
    assert!(matches!(tool.send(GesturePhase::Stream, Some((origin.clone(), leaf.clone()))).unwrap(), ToolStep::Open));
    let state = tool.persist().unwrap();
    assert!(semio_framework_pack_json::to_json_string(&state.context).len() < 512);
    assert!(semio_framework_pack_json::to_json_string(&state.entries[0].1).len() < 512);
    assert_eq!(DragOrigin::from_value(state.context.clone()).unwrap(), origin);
    let mut committed = DragTool::resume(&state).unwrap();
    let ToolStep::Committed(_, leaves) = committed.send(GesturePhase::Commit, None).unwrap() else { panic!("expected one mesh edit") };
    assert_eq!(leaves, vec![leaf]);
    let mut cancelled = DragTool::resume(&state).unwrap();
    cancelled.abort(ToolAbortReason::Tool);
    assert!(cancelled.persist().is_none());
    let ContainerShape3d::Mesh { scale, .. } = &mut document.containers[0].shape else { unreachable!() };
    *scale = [2.0; 3];
    assert!(origin.target_leaf(&document, [0.0; 3], None, true).is_none());
}

#[test]
fn streamed_drag_freezes_origin_and_commits_one_leaf() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🎭️modes/✏️edit/🛠️tools/🪺️nest/🧪️tests/🧫️fixtures/🔣️drag-pin.json")).unwrap();
    let origin: Nest3dMutation = semio_framework_pack_json::from_json_str(&fixture["events"][1]["hold"][0].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let Nest3dMutation::MovePlacements(placements) = &origin else { unreachable!() };
    let grabbed = DragOrigin::Placements { placements: placements.clone(), baseline: String::new(), geometry_source: String::new(), child_identity: None, child_references: None, projection: None };
    let moved: Nest3dMutation = semio_framework_pack_json::from_json_str(&fixture["events"][3]["commit"][0].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let mut tool = DragTool::start("translateSelection", "actor", "").unwrap();
    assert!(matches!(tool.send(GesturePhase::Stream, Some((grabbed.clone(), origin))).unwrap(), ToolStep::Open));
    let mut tool = DragTool::resume(&tool.persist().unwrap()).unwrap();
    assert!(matches!(tool.send(GesturePhase::Stream, Some((grabbed.clone(), moved.clone()))).unwrap(), ToolStep::Open));
    let state = tool.persist().unwrap();
    assert_eq!(DragOrigin::from_value(state.context.clone()).unwrap(), grabbed);
    assert_eq!(state.entries.len(), 1);
    let mut tool = DragTool::resume(&state).unwrap();
    let ToolStep::Committed(_, leaves) = tool.send(GesturePhase::Commit, None).unwrap() else { panic!("expected one committed leaf") };
    assert_eq!(leaves, vec![moved]);
    let mut cancelled = DragTool::resume(&state).unwrap();
    cancelled.abort(ToolAbortReason::Tool);
    assert!(cancelled.persist().is_none());
}
