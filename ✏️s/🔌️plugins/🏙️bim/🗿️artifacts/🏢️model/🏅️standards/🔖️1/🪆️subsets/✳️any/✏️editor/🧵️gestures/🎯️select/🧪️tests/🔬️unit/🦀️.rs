use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Axis;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::Step;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_coordination::editor::bim::gestures::opening::{cut_outline, fitted_offset, nearest_host, HostHit};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::{axis_ends, axis_length, axis_of, axis_point_at, bounds, bulge_through, dist, flatten, from_point2, point2, same, P};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::{length_label, Pointer, Tool, ToolContext, PICK_PIXELS};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::{Mark, Preview, Style};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_entities::editor::bim::entities::kind_holding;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::mutations::placement::{placement_issue, width_of};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::plan_linework::PlanLinework;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Vertex;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
#[allow(unused_imports)]
use std::collections::BTreeMap;
use semio_s_artifact_bim_model_move_storey::editor::bim::gestures::select::{Outline, plan_marks, section_marks, outline_handles};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::{Modifiers, Pick, Surface, ToolEvent};
use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::Shape;
use semio_s_artifact_bim_model_bim::editor::bim::fixture::{room, Rig};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::Opening;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{OpeningKind, Point2};

fn target(kind: &str, id: &str) -> (String, String) {
    (kind.to_string(), id.to_string())
}

fn room_with_window() -> ModelSnapshot {
    let mut snapshot = room();
    snapshot.openings.cold_insert("o-1".into(), Opening { host: "w-south".into(), kind: OpeningKind::Window { window_type: "win-12".into() }, offset: 2.0, sill_override: None, width: None, height: None, flip_hand: false, flip_facing: false, reveal_depth: None, reveal_material: None, name: "Window 1".into() });
    snapshot
}

fn only_mutation(step: &Step) -> &ModelMutation {
    match step.mutations.as_slice() {
        [mutation] => mutation,
        other => panic!("one mutation expected, got {other:?}"),
    }
}

#[semio_framework_async_macros::async_test]
async fn a_press_on_an_element_selects_it_with_the_framework_merge_modes() {
    let mut rig = Rig::plan("select", room());
    let step = rig.down(4.0, 0.0);
    assert_eq!(step.pick, Some(Pick { targets: vec![target("wall", "w-south")], merge: "replace" }));
    assert!(step.mutations.is_empty(), "selection is never a mutation");
    rig.up(4.0, 0.0);
    rig.selected = Vec::new();
    let shifted = rig.send(ToolEvent::Down(rig.pointer(4.0, 0.0, Modifiers { shift: true, ctrl: false, alt: false, meta: false })));
    assert_eq!(shifted.pick.map(|pick| pick.merge), Some("additive"));
    rig.up(4.0, 0.0);
    rig.selected = vec!["w-south".into(), "w-east".into()];
    let held = rig.send(ToolEvent::Down(rig.pointer(4.0, 0.0, Modifiers { shift: false, ctrl: true, alt: false, meta: false })));
    assert_eq!(held.pick, None, "a press on a selected element keeps the selection");
    let subtracted = rig.send(ToolEvent::Up(rig.pointer(4.0, 0.0, Modifiers { shift: false, ctrl: true, alt: false, meta: false })));
    assert_eq!(subtracted.pick.map(|pick| pick.merge), Some("subtractive"));
}

#[semio_framework_async_macros::async_test]
async fn dragging_a_selected_element_moves_the_whole_selection_and_with_ctrl_copies_it() {
    let mut rig = Rig::plan("select", room());
    rig.selected = vec!["w-south".into(), "w-east".into()];
    assert_eq!(rig.down(2.0, 0.0).pick, None);
    rig.mv(2.0, -3.0);
    assert!(rig.shows(Shape::Path), "the moved selection is ghosted");
    let step = rig.up(2.0, -3.0);
    let ModelMutation::MoveElements(moved) = only_mutation(&step) else { panic!("a move-elements") };
    assert_eq!((moved.ids.clone(), moved.vector.clone()), (vec!["w-south".to_string(), "w-east".to_string()], Point2 { x: 0.0, y: -3.0 }));
    let mut rig = Rig::plan("select", room());
    rig.selected = vec!["w-south".into()];
    rig.down(2.0, 0.0);
    let copied = rig.send(ToolEvent::Up(rig.pointer(2.0, -3.0, Modifiers { shift: false, ctrl: true, alt: false, meta: false })));
    assert!(matches!(only_mutation(&copied), ModelMutation::CopyElements(_)));
    assert_eq!(copied.pick.map(|pick| pick.targets.len()), Some(1));
}

#[semio_framework_async_macros::async_test]
async fn a_press_on_nothing_clears_the_selection_and_a_drag_selects_what_the_marquee_contains() {
    let mut rig = Rig::plan("select", room());
    let clear = rig.down(-1.0, -1.0);
    assert_eq!(clear.pick, Some(Pick { targets: Vec::new(), merge: "replace" }));
    rig.mv(9.0, 7.0);
    assert!(rig.shows(Shape::Path), "the marquee is drawn");
    let step = rig.up(9.0, 7.0);
    let mut ids: Vec<String> = step.pick.expect("a marquee selects").targets.into_iter().map(|(_, id)| id).collect();
    ids.sort();
    assert_eq!(ids, vec!["w-east", "w-north", "w-south", "w-west"], "left to right selects what the rectangle contains");
    let mut rig = Rig::plan("select", room());
    rig.down(9.0, 7.0);
    let touching = rig.up(4.0, 2.0);
    assert!(touching.pick.expect("a crossing marquee selects").targets.iter().all(|(kind, _)| kind == "wall"));
    let mut rig = Rig::plan("select", room());
    rig.down(2.0, 1.0);
    let contained = rig.up(6.0, 5.0);
    assert!(contained.pick.expect("a marquee selects").targets.is_empty(), "left to right selects only what is fully inside");
}

#[semio_framework_async_macros::async_test]
async fn dragging_the_end_handle_of_the_selected_wall_sets_its_axis() {
    let mut rig = Rig::plan("select", room());
    rig.selected = vec!["w-south".into()];
    assert!(rig.down(0.02, 0.01).pick.is_none(), "a press on a handle picks nothing");
    rig.mv(-1.0, 0.5);
    assert!(rig.shows(Shape::Path), "the dragged wall is ghosted");
    let step = rig.up(-1.0, 0.5);
    let ModelMutation::SetWallAxis(set) = only_mutation(&step) else { panic!("a set-wall-axis") };
    assert_eq!((set.id.as_str(), set.axis.clone()), ("w-south", Axis::Line { start: Point2 { x: -1.0, y: 0.5 }, end: Point2 { x: 8.0, y: 0.0 } }));
    assert_eq!(rig.snapshot.walls["w-south"].axis, set.axis);
}

#[semio_framework_async_macros::async_test]
async fn dragging_the_midpoint_handle_bends_the_wall_through_the_pointer() {
    let mut rig = Rig::plan("select", room());
    rig.selected = vec!["w-south".into()];
    rig.down(4.0, 0.01);
    rig.mv(4.0, -1.0);
    let step = rig.up(4.0, -1.0);
    let ModelMutation::SetWallAxis(set) = only_mutation(&step) else { panic!("a set-wall-axis") };
    let Axis::Arc { start, end, bulge } = &set.axis else { panic!("an arc, got {:?}", set.axis) };
    assert_eq!(((start.x, start.y), (end.x, end.y)), ((0.0, 0.0), (8.0, 0.0)));
    assert!((bulge - 0.25).abs() < 1e-9, "a sagitta of 1 over a chord of 8 is bulge 0.25, got {bulge}");
    rig.selected = vec!["w-south".into()];
    rig.down(4.0, -1.0);
    let straight = rig.up(4.0, 0.0);
    let ModelMutation::SetWallAxis(set) = only_mutation(&straight) else { panic!("a set-wall-axis") };
    assert!(matches!(set.axis, Axis::Line { .. }), "dragging the curve handle back onto the chord straightens the wall");
}

#[semio_framework_async_macros::async_test]
async fn the_handles_show_only_for_exactly_one_selected_wall() {
    let snapshot = room();
    assert_eq!(plan_marks(&snapshot, &["w-south".into()]).len(), 3);
    assert!(plan_marks(&snapshot, &["w-south".into(), "w-east".into()]).is_empty() && plan_marks(&snapshot, &[]).is_empty());
}

#[semio_framework_async_macros::async_test]
async fn an_opening_slides_along_its_wall_and_onto_another_one() {
    let mut rig = Rig::plan("select", room_with_window());
    let press = rig.down(2.0, 0.0);
    assert_eq!(press.pick.map(|pick| pick.targets), Some(vec![target("opening", "o-1")]));
    rig.mv(5.0, 0.0);
    assert!(rig.shows(Shape::Path), "the cut ghost slides");
    let step = rig.up(5.0, 0.0);
    let ModelMutation::MoveOpening(slide) = only_mutation(&step) else { panic!("a move-opening") };
    assert_eq!((slide.id.as_str(), slide.offset, slide.host.clone()), ("o-1", 5.0, None));
    rig.down(5.0, 0.0);
    let step = rig.up(3.0, 6.0);
    let ModelMutation::MoveOpening(rehost) = only_mutation(&step) else { panic!("a move-opening") };
    assert_eq!((rehost.offset, rehost.host.clone()), (5.0, Some("w-north".to_string())), "onto the north wall, 5 m from its start");
}

#[semio_framework_async_macros::async_test]
async fn an_opening_that_would_overlap_or_not_move_is_left_alone() {
    let mut snapshot = room_with_window();
    snapshot.openings.cold_insert("o-2".into(), Opening { host: "w-south".into(), kind: OpeningKind::Window { window_type: "win-12".into() }, offset: 5.0, sill_override: None, width: None, height: None, flip_hand: false, flip_facing: false, reveal_depth: None, reveal_material: None, name: "Window 2".into() });
    let mut rig = Rig::plan("select", snapshot);
    rig.down(2.0, 0.0);
    assert!(rig.up(5.2, 0.0).mutations.is_empty(), "onto its neighbour: refused before it is written");
    rig.down(2.0, 0.0);
    assert!(rig.up(2.0, 0.0).mutations.is_empty(), "released where it was: nothing to write");
}

#[semio_framework_async_macros::async_test]
async fn the_storey_height_handle_of_the_section_sets_the_storey_height() {
    let surface = Surface::Section { start: [0.0, 0.0], end: [8.0, 0.0] };
    let mut rig = Rig::on("select", room(), surface.clone());
    assert!(rig.down(4.0, 1.0).mutations.is_empty(), "away from a storey top nothing is grabbed");
    rig.up(4.0, 1.0);
    rig.down(4.0, 3.0);
    rig.mv(4.0, 3.6);
    assert!(rig.shows(Shape::Path) && rig.shows(Shape::Label), "the new top line and the height are shown");
    let step = rig.up(4.0, 3.62);
    let ModelMutation::SetStoreyHeight(set) = only_mutation(&step) else { panic!("a set-storey-height") };
    assert_eq!(set.id, "st-ground");
    assert!((set.height - 3.6).abs() < 1e-9, "snapped to 5 cm: {}", set.height);
    assert!((rig.snapshot.storeys["st-ground"].height - 3.6).abs() < 1e-9);
    let marks = section_marks(&semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::with_inference(None, &rig.snapshot, |inference| inference.clone()), [0.0, 0.0], [8.0, 0.0]);
    assert_eq!(marks.len(), 4, "a guide and a handle for each of the two storeys");
}

#[semio_framework_async_macros::async_test]
async fn a_lowered_storey_keeps_at_least_half_a_metre_and_an_unchanged_height_writes_nothing() {
    let mut rig = Rig::on("select", room(), Surface::Section { start: [0.0, 0.0], end: [8.0, 0.0] });
    rig.down(4.0, 3.0);
    let step = rig.up(4.0, 0.1);
    let ModelMutation::SetStoreyHeight(set) = only_mutation(&step) else { panic!("a set-storey-height") };
    assert_eq!(set.height, 0.5);
    let mut rig = Rig::on("select", room(), Surface::Section { start: [0.0, 0.0], end: [8.0, 0.0] });
    rig.down(4.0, 3.0);
    assert!(rig.up(4.0, 3.01).mutations.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn escape_drops_a_drag_without_a_trace() {
    let mut rig = Rig::plan("select", room());
    rig.selected = vec!["w-south".into()];
    rig.down(0.02, 0.01);
    rig.mv(-1.0, 0.5);
    rig.escape();
    assert!(rig.up(-1.0, 0.5).mutations.is_empty());
    assert_eq!(rig.snapshot, room());
}

fn room_with_outlines() -> ModelSnapshot {
    let mut snapshot = room();
    for (kind, id) in [("slab", "slab-1"), ("roof", "roof-1")] {
        let create = semio_s_artifact_bim_model_entities::editor::bim::entities::kind_of(kind).and_then(|row| row.create).expect("a creatable kind");
        let mutation = create(&snapshot, id, "st-ground", "Sample").expect("creates");
        snapshot = semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::apply_model_mutation(&snapshot, &mutation).expect("applies");
    }
    snapshot
}

#[semio_framework_async_macros::async_test]
async fn the_corners_of_the_one_selected_slab_or_roof_are_handles_and_nothing_else_is() {
    let snapshot = room_with_outlines();
    let corners = |selected: &[&str]| outline_handles(&snapshot, &selected.iter().map(|id| id.to_string()).collect::<Vec<_>>()).map(|(id, outline, corners)| (id, outline, corners.len()));
    assert_eq!(corners(&["slab-1"]), Some(("slab-1".to_string(), Outline::Slab, 4)));
    assert_eq!(corners(&["roof-1"]), Some(("roof-1".to_string(), Outline::Roof, 4)));
    assert_eq!(corners(&["slab-1", "roof-1"]), None, "two selected outlines have no handles");
    assert_eq!(corners(&["w-south"]), None);
    let marks = plan_marks(&snapshot, &["slab-1".to_string()]);
    assert_eq!(marks.iter().filter(|mark| mark.shape == Shape::Dot).count(), 8, "a handle dot on every corner and every edge");
}

#[semio_framework_async_macros::async_test]
async fn dragging_a_slab_corner_writes_one_set_slab_boundary_and_keeps_the_other_corners_and_holes() {
    let mut rig = Rig::plan("select", room_with_outlines());
    rig.selected = vec!["slab-1".into()];
    let before = rig.snapshot.slabs["slab-1"].clone();
    rig.down(4.0, 4.0);
    rig.mv(6.0, 5.0);
    assert!(rig.shows(Shape::Path), "the moved outline shows as a ghost while dragging");
    let step = rig.up(6.0, 5.0);
    assert!(matches!(only_mutation(&step), ModelMutation::SetSlabBoundary(set) if set.id == "slab-1"));
    let after = &rig.snapshot.slabs["slab-1"];
    assert_eq!((after.boundary[2].point.x, after.boundary[2].point.y), (6.0, 5.0));
    assert_eq!((&after.boundary[0], &after.boundary[1], &after.boundary[3]), (&before.boundary[0], &before.boundary[1], &before.boundary[3]));
    assert_eq!(after.holes, before.holes);
}

#[semio_framework_async_macros::async_test]
async fn dragging_a_roof_corner_writes_one_set_roof_footprint() {
    let mut rig = Rig::plan("select", room_with_outlines());
    rig.selected = vec!["roof-1".into()];
    rig.down(0.0, 4.0);
    rig.mv(-1.0, 7.0);
    let step = rig.up(-1.0, 7.0);
    assert!(matches!(only_mutation(&step), ModelMutation::SetRoofFootprint(set) if set.id == "roof-1"));
    assert_eq!((rig.snapshot.roofs["roof-1"].footprint[3].point.x, rig.snapshot.roofs["roof-1"].footprint[3].point.y), (-1.0, 7.0));
}

#[semio_framework_async_macros::async_test]
async fn a_drag_that_ends_where_it_began_or_a_press_away_from_the_corners_writes_nothing() {
    let mut rig = Rig::plan("select", room_with_outlines());
    rig.selected = vec!["slab-1".into()];
    rig.down(4.0, 4.0);
    assert!(rig.up(4.0, 4.0).mutations.is_empty(), "the corner did not move");
    let away = rig.down(2.0, 2.0);
    assert!(away.mutations.is_empty() && away.pick.is_some(), "away from the corners the press picks as it always does");
}

fn room_with_duct() -> ModelSnapshot {
    let mut snapshot = room();
    let storey = snapshot.walls["w-south"].storey.clone();
    let vertex = |x: f64, y: f64, z: f64| semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Point3 { x, y, z };
    snapshot.mep_elements.cold_insert("m-1".into(), semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::MepElement { storey, system: semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::MepSystem::Supply, shape: semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::MepShape::Duct { width: 0.3, height: 0.2 }, path: vec![vertex(2.0, 3.0, 2.5), vertex(5.0, 3.0, 2.5), vertex(5.0, 3.0, 3.1)], name: "Duct 1".into() });
    snapshot
}

#[semio_framework_async_macros::async_test]
async fn the_vertices_of_the_selected_mep_element_are_handles_and_dragging_one_reroutes_it_at_its_own_elevation() {
    let mut rig = Rig::plan("select", room_with_duct());
    rig.selected = vec!["m-1".into()];
    assert_eq!(plan_marks(&rig.snapshot, &rig.selected).len(), 3, "a dot on every vertex");
    assert!(plan_marks(&rig.snapshot, &[]).is_empty());
    assert!(rig.down(5.0, 3.0).mutations.is_empty());
    rig.mv(5.0, 4.5);
    assert!(rig.shows(Shape::Path) && rig.shows(Shape::Dot), "the ghost of the new route");
    let step = rig.up(5.0, 4.5);
    let ModelMutation::SetMepElement(leaf) = only_mutation(&step) else { panic!("a set-mep-element") };
    let path = leaf.path.clone().expect("the new path");
    assert_eq!((path.len(), path[1].x, path[1].y, path[1].z), (3, 5.0, 4.5, 2.5), "the first of the two vertices on that point moves, keeping its own elevation");
    assert_eq!(rig.snapshot.mep_elements["m-1"].path[0], semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Point3 { x: 2.0, y: 3.0, z: 2.5 });
}

#[semio_framework_async_macros::async_test]
async fn a_drag_that_does_not_move_a_vertex_writes_nothing() {
    let mut rig = Rig::plan("select", room_with_duct());
    rig.selected = vec!["m-1".into()];
    rig.down(2.0, 3.0);
    assert!(rig.up(2.0, 3.0).mutations.is_empty(), "released where it was pressed");
    rig.down(5.0, 3.0);
    let step = rig.up(5.0, 3.0);
    assert!(step.mutations.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn a_hidden_element_is_neither_picked_boxed_nor_snapped_to() {
    let mut rig = Rig::plan("select", room());
    rig.hidden = vec!["w-south".into()];
    assert_eq!(rig.down(4.0, 0.0).pick, Some(Pick { targets: Vec::new(), merge: "replace" }), "a press on a hidden wall is a press on nothing");
    rig.up(4.0, 0.0);
    rig.down(-1.0, -1.0);
    let boxed = rig.up(9.0, 7.0).pick.expect("a marquee selects");
    assert_eq!(boxed.targets.len(), 3);
    assert!(boxed.targets.iter().all(|(_, id)| id != "w-south"));
    let mut rig = Rig::plan("wall", room());
    rig.hidden = vec!["w-south".into(), "w-west".into()];
    rig.down(0.004, 0.003);
    let step = rig.down(3.0, 2.0);
    let ModelMutation::CreateWall(create) = only_mutation(&step) else { panic!("a create-wall") };
    let Axis::Line { start, .. } = &create.wall.axis else { panic!("a line") };
    assert_eq!((start.x, start.y), (0.004, 0.003), "the corner of two hidden walls does not attract the point");
}

#[semio_framework_async_macros::async_test]
async fn what_an_isolate_list_leaves_out_and_the_openings_of_a_hidden_host_cannot_be_picked_or_boxed() {
    let mut rig = Rig::plan("select", room_with_window());
    rig.hidden = vec!["w-south".into()];
    assert_eq!(rig.down(2.0, 0.0).pick, Some(Pick { targets: Vec::new(), merge: "replace" }), "a window follows its hidden wall");
    rig.up(2.0, 0.0);
    let mut rig = Rig::plan("select", room_with_window());
    rig.isolated = vec!["w-east".into()];
    assert_eq!(rig.down(4.0, 0.0).pick, Some(Pick { targets: Vec::new(), merge: "replace" }));
    rig.up(4.0, 0.0);
    rig.down(9.0, 7.0);
    let boxed = rig.up(-1.0, -1.0).pick.expect("a marquee selects");
    assert_eq!(boxed.targets, vec![target("wall", "w-east")]);
}

#[semio_framework_async_macros::async_test]
async fn a_slab_edge_drags_both_its_corners_and_ctrl_adds_or_removes_one() {
    let mut rig = Rig::plan("select", room_with_outlines());
    rig.selected = vec!["slab-1".into()];
    let ring: Vec<[f64; 2]> = rig.snapshot.slabs["slab-1"].boundary.iter().map(|vertex| [vertex.point.x, vertex.point.y]).collect();
    let middle = [(ring[0][0] + ring[1][0]) / 2.0, (ring[0][1] + ring[1][1]) / 2.0];
    rig.down(middle[0], middle[1]);
    rig.mv(middle[0], middle[1] - 1.0);
    let step = rig.up(middle[0], middle[1] - 1.0);
    let ModelMutation::SetSlabBoundary(set) = only_mutation(&step) else { panic!("a set-slab-boundary") };
    assert_eq!(set.boundary.len(), ring.len());
    assert!((set.boundary[0].point.y - (ring[0][1] - 1.0)).abs() < 1e-9 && (set.boundary[1].point.y - (ring[1][1] - 1.0)).abs() < 1e-9);
    let ctrl = Modifiers { shift: false, ctrl: true, alt: false, meta: false };
    let corner = [set.boundary[0].point.x, set.boundary[0].point.y];
    rig.send(ToolEvent::Down(rig.pointer(corner[0], corner[1], ctrl)));
    let removed = rig.send(ToolEvent::Up(rig.pointer(corner[0], corner[1], ctrl)));
    assert_eq!(removed.mutations.len(), usize::from(ring.len() > 3));
}

/// 🎯️ Table-driven: every case of the committed table sends its events in order and compares the mutation kinds and the picked count each one answers.
#[semio_framework_async_macros::async_test]
async fn every_gesture_of_the_table_answers_what_the_table_says() {
    let table: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).expect("the gesture table");
    for case in table["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("name");
        let ids = |key: &str| case[key].as_array().expect(key).iter().map(|id| id.as_str().expect("an id").to_string()).collect::<Vec<_>>();
        let mut rig = Rig::plan(case["utility"].as_str().expect("utility"), room());
        rig.selected = ids("selected");
        rig.hidden = ids("hidden");
        for (number, (step, expected)) in case["steps"].as_array().expect("steps").iter().zip(case["expect"].as_array().expect("expect")).enumerate() {
            let at = |index: usize| step[index].as_f64().expect("a coordinate");
            let held = step[3].as_str().unwrap_or_default();
            let modifiers = Modifiers { shift: held == "shift", ctrl: held == "ctrl", alt: held == "alt", meta: held == "meta" };
            let answer = match step[0].as_str().expect("an event") {
                "down" => rig.send(ToolEvent::Down(rig.pointer(at(1), at(2), modifiers))),
                "move" => rig.send(ToolEvent::Move(rig.pointer(at(1), at(2), modifiers))),
                "up" => rig.send(ToolEvent::Up(rig.pointer(at(1), at(2), modifiers))),
                "key" => rig.key(semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::GestureKey::Back).1,
                other => panic!("{name}: unknown event {other}"),
            };
            let kinds: Vec<String> = answer.mutations.iter().map(|mutation| format!("{mutation:?}").split(['(', ' ', '{']).next().unwrap_or_default().to_string()).collect();
            let wanted: Vec<String> = expected["mutations"].as_array().expect("mutations").iter().map(|kind| kind.as_str().expect("a kind").to_string()).collect();
            assert_eq!(kinds, wanted, "{name}: mutations of event {number}");
            assert_eq!(answer.pick.map(|pick| pick.targets.len() as u64), expected["picked"].as_u64(), "{name}: pick of event {number}");
        }
    }
}

//#region 🔖️Oracle
const ORACLE: &str = include_str!("../📐️oracle/🔣️.json");

fn oracle() -> serde_json::Value {
    serde_json::from_str(ORACLE).expect("the oracle table parses")
}

fn pair(value: &serde_json::Value) -> [f64; 2] {
    [value[0].as_f64().expect("x"), value[1].as_f64().expect("y")]
}

fn peer(at: [f64; 2]) -> kurbo::Point {
    kurbo::Point::new(at[0], at[1])
}

/// 🦜️ The foot of `from` on the unbounded line through `a` and `b`, as kurbo computes it.
fn foot(a: [f64; 2], b: [f64; 2], from: [f64; 2]) -> [f64; 2] {
    use kurbo::{ParamCurve, ParamCurveNearest};
    let along = peer(b) - peer(a);
    let line = kurbo::Line::new(peer(a) - along * 100.0, peer(b) + along * 100.0);
    let at = line.eval(line.nearest(peer(from), 1e-12).t);
    [at.x, at.y]
}

fn close(a: [f64; 2], b: [f64; 2]) -> bool {
    dist(a, b) < 1e-6
}

#[test]
fn perpendicular_and_extension_snaps_land_where_kurbo_puts_the_foot() {
    use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::snap::{snap, SnapKind, SnapRequest};
    let snapshot = room();
    for (family, kind) in [("perpendicular", SnapKind::Perpendicular), ("extension", SnapKind::Extension)] {
        for case in oracle()[family].as_array().expect("cases") {
            let (a, b, pointer, want) = (pair(&case["wall"][0]), pair(&case["wall"][1]), pair(&case["pointer"]), pair(&case["point"]));
            let anchor = case.get("anchor").map(pair);
            assert!(close(foot(a, b, anchor.unwrap_or(pointer)), want), "the table agrees with kurbo: {case}");
            let hit = snap(&snapshot, pointer, &SnapRequest { storey: Some("st-ground"), tolerance: 0.04, anchor, ..SnapRequest::default() });
            assert_eq!(hit.kind, kind, "{case}");
            assert!(close(hit.point, want), "{case}: {:?}", hit.point);
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn a_dragged_slab_edge_ends_where_kurbo_translates_it() {
    use kurbo::Shape as _;
    let case = &oracle()["edgeDrag"];
    let ring: Vec<[f64; 2]> = case["ring"].as_array().expect("ring").iter().map(pair).collect();
    let (edge, by) = (case["edge"].as_u64().expect("edge") as usize, pair(&case["by"]));
    let mut rig = Rig::plan("select", room());
    let boundary = ring.iter().map(|at| Vertex { point: point2(*at), bulge: 0.0 }).collect();
    let placed = ModelMutation::SetSlabBoundary(semio_s_artifact_bim_model_mut_any_5::standards::v1::subsets::any::schema::mutations::set_slab_boundary::SetSlabBoundary { id: "slab-1".into(), boundary, holes: Vec::new() });
    rig.snapshot = semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::apply_model_mutation(&rig.snapshot, &placed).expect("the ring applies");
    rig.selected = vec!["slab-1".into()];
    let next = ring[(edge + 1) % ring.len()];
    let from = [(ring[edge][0] + next[0]) / 2.0, (ring[edge][1] + next[1]) / 2.0];
    rig.down(from[0], from[1]);
    rig.mv(from[0] + by[0], from[1] + by[1]);
    rig.up(from[0] + by[0], from[1] + by[1]);
    let got: Vec<[f64; 2]> = rig.snapshot.slabs["slab-1"].boundary.iter().map(|vertex| [vertex.point.x, vertex.point.y]).collect();
    let mut path = kurbo::BezPath::new();
    for (index, at) in ring.iter().enumerate() {
        let moved = if index == edge || index == (edge + 1) % ring.len() { kurbo::Affine::translate((by[0], by[1])) * peer(*at) } else { peer(*at) };
        assert!(close([moved.x, moved.y], pair(&case["result"][index])), "the table agrees with kurbo");
        assert!(close(got[index], [moved.x, moved.y]), "corner {index}: {:?}", got[index]);
        if index == 0 { path.move_to(moved) } else { path.line_to(moved) }
    }
    path.close_path();
    assert!((path.area().abs() - case["area"].as_f64().expect("area")).abs() < 1e-9);
}

#[semio_framework_async_macros::async_test]
async fn a_mirrored_wall_stands_where_kurbo_reflects_it() {
    let case = &oracle()["mirror"];
    let (start, end) = (pair(&case["wall"][0]), pair(&case["wall"][1]));
    let (a, b) = (pair(&case["line"][0]), pair(&case["line"][1]));
    let reflected = |at: [f64; 2]| {
        let on = foot(a, b, at);
        [2.0 * on[0] - at[0], 2.0 * on[1] - at[1]]
    };
    let want = [reflected(end), reflected(start)];
    assert!(close(want[0], pair(&case["copy"][0])) && close(want[1], pair(&case["copy"][1])), "the table agrees with kurbo");
    let mut rig = Rig::plan("mirror", room());
    rig.selected = vec!["w-south".into()];
    rig.click(a[0], a[1]);
    let step = rig.click(b[0], b[1]);
    let ModelMutation::MirrorElements(mirror) = only_mutation(&step) else { panic!("a mirror-elements") };
    let minted = semio_s_artifact_bim_model_modify::standards::v1::subsets::any::schema::mutations::modify::mint(mirror.prefix.as_deref().expect("copies by default"), 1, 0);
    let (got_start, got_end) = axis_ends(&rig.snapshot.walls[&minted].axis);
    assert!(close(got_start, want[0]) && close(got_end, want[1]), "{got_start:?} {got_end:?}");
}

#[test]
fn the_height_a_camera_sees_is_the_one_kurbo_finds_on_the_ray() {
    use kurbo::{ParamCurve, ParamCurveNearest};
    use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::Eye;
    let triple = |value: &serde_json::Value| (!value.is_null()).then(|| [value[0].as_f64().expect("x"), value[1].as_f64().expect("y"), value[2].as_f64().expect("z")]);
    for case in oracle()["height"].as_array().expect("cases") {
        let eye = Eye { position: triple(&case["camera"]).expect("camera"), direction: triple(&case["direction"]), floor: case["floor"].as_f64().expect("floor") };
        let (at, column, want) = (pair(&case["point"]), pair(&case["column"]), case["height"].as_f64().expect("height"));
        let ray = eye.direction.unwrap_or([at[0] - eye.position[0], at[1] - eye.position[1], eye.floor - eye.position[2]]);
        let line = kurbo::Line::new(peer([at[0] - ray[0] * 10.0, at[1] - ray[1] * 10.0]), peer([at[0] + ray[0] * 10.0, at[1] + ray[1] * 10.0]));
        let t = line.nearest(peer(column), 1e-12).t;
        assert!(dist([line.eval(t).x, line.eval(t).y], column) < 1e-6, "the ray crosses the column: {case}");
        assert!((eye.floor + ray[2] * (20.0 * t - 10.0) - want).abs() < 1e-6, "the table agrees with kurbo: {case}");
        assert!((eye.height(at, column).expect("a slanted ray") - want).abs() < 1e-9);
        assert!(eye.distance(at, [column[0], column[1], want]) < 1e-9);
    }
}
//#endregion 🔖️Oracle

//#region 🔖️Held
fn created_column() -> (ModelSnapshot, String) {
    let mut rig = Rig::plan("column", room());
    let before: Vec<String> = rig.snapshot.columns.keys().cloned().collect();
    rig.click(2.0, 3.0);
    let id = rig.snapshot.columns.keys().find(|id| !before.contains(id)).cloned().expect("a column");
    (rig.snapshot, id)
}

#[semio_framework_async_macros::async_test]
async fn the_top_of_a_column_is_dragged_in_3d_by_the_height_the_camera_sees_and_can_be_typed() {
    use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::Eye;
    let (snapshot, id) = created_column();
    let top = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::with_inference(None, &snapshot, |inference| inference.storey_levels["st-ground"].top_elevation);
    let camera = [10.0, -10.0, 12.0];
    let seen = |height: f64| {
        let reach = camera[2] / (camera[2] - height);
        (camera[0] + reach * (2.0 - camera[0]), camera[1] + reach * (3.0 - camera[1]))
    };
    let world = || {
        let mut rig = Rig::on("select", snapshot.clone(), Surface::World { storey: "st-ground".into() });
        rig.selected = vec![id.clone()];
        rig.eye = Some(Eye { position: camera, direction: None, floor: 0.0 });
        rig
    };
    let mut rig = world();
    let (x, y) = seen(top);
    rig.down(x, y);
    let (x, y) = seen(top + 0.5);
    rig.mv(x, y);
    assert!(rig.preview.marks.iter().any(|mark| mark.heights.len() == 2), "the column is drawn upright");
    let step = rig.up(x, y);
    assert!(matches!(only_mutation(&step), ModelMutation::SetColumn(_)));
    let mut rig = world();
    let (x, y) = seen(top);
    rig.down(x, y);
    let step = rig.typed("2.5");
    assert!(matches!(only_mutation(&step), ModelMutation::SetColumn(_)));
    assert!(rig.up(x, y).mutations.is_empty(), "the release after a typed value writes nothing more");
}

#[semio_framework_async_macros::async_test]
async fn a_press_the_host_found_on_the_selection_drags_it_from_wherever_it_landed() {
    let mut rig = Rig::on("select", room(), Surface::World { storey: "st-ground".into() });
    rig.selected = vec!["w-south".into()];
    assert_eq!(rig.down(20.0, 20.0).pick, None);
    rig.mv(21.0, 22.0);
    let step = rig.up(21.0, 22.0);
    let ModelMutation::MoveElements(moved) = only_mutation(&step) else { panic!("a move-elements") };
    assert_eq!(moved.vector, Point2 { x: 1.0, y: 2.0 });
}

#[semio_framework_async_macros::async_test]
async fn a_typed_length_releases_a_dragged_railing_point_at_that_distance_from_where_it_stood() {
    let mut drawn = Rig::plan("railing", room());
    drawn.click(20.0, 20.0);
    drawn.click(23.0, 20.0);
    drawn.send(ToolEvent::Finish);
    let id = drawn.snapshot.railings.keys().next().cloned().expect("a railing");
    let mut rig = Rig::plan("select", drawn.snapshot);
    rig.selected = vec![id.clone()];
    rig.down(23.0, 20.0);
    rig.mv(23.0, 22.0);
    let step = rig.typed("1.5");
    assert_eq!(step.mutations.len(), 1);
    let path: Vec<[f64; 2]> = rig.snapshot.railings[&id].path.iter().map(|point| [point.x, point.y]).collect();
    assert!(close(path[1], [23.0, 21.5]), "{path:?}");
}

#[semio_framework_async_macros::async_test]
async fn a_height_typed_while_a_wall_is_drawn_is_the_height_of_the_walls_that_follow() {
    use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::GestureKey;
    use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::TopConstraint;
    let mut rig = Rig::plan("wall", room());
    rig.click(20.0, 20.0);
    rig.mv(24.0, 20.0);
    rig.key(GestureKey::Next);
    rig.key(GestureKey::Next);
    assert!(rig.typed("2.6").mutations.is_empty());
    let step = rig.click(24.0, 20.0);
    let ModelMutation::CreateWall(created) = only_mutation(&step) else { panic!("a wall") };
    assert_eq!(created.wall.top, TopConstraint::Unconnected { height: 2.6 });
}
//#endregion 🔖️Held

#[semio_framework_async_macros::async_test]
async fn a_corner_of_a_triangle_is_not_removed_and_the_author_is_told() {
    use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::CORNER_MINIMUM;
    let mut rig = Rig::plan("select", room());
    let boundary = [[30.0, 30.0], [34.0, 30.0], [32.0, 33.0]].iter().map(|at| Vertex { point: point2(*at), bulge: 0.0 }).collect();
    let placed = ModelMutation::SetSlabBoundary(semio_s_artifact_bim_model_mut_any_5::standards::v1::subsets::any::schema::mutations::set_slab_boundary::SetSlabBoundary { id: "slab-1".into(), boundary, holes: Vec::new() });
    rig.snapshot = semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::apply_model_mutation(&rig.snapshot, &placed).expect("the triangle applies");
    rig.selected = vec!["slab-1".into()];
    let ctrl = Modifiers { shift: false, ctrl: true, alt: false, meta: false };
    rig.send(ToolEvent::Down(rig.pointer(30.0, 30.0, ctrl)));
    let step = rig.send(ToolEvent::Up(rig.pointer(30.0, 30.0, ctrl)));
    assert!(step.mutations.is_empty() && step.refused == Some(CORNER_MINIMUM));
}

//#region 🔖️Tab
const TAB: &str = include_str!("../🔁️tab/🔣️.json");

#[test]
fn tab_has_a_target_exactly_where_the_table_says() {
    use semio_s_artifact_bim_model_bim::editor::bim::fixture::furnished;
    use semio_s_artifact_bim_model_move_storey::editor::bim::gestures::overlay::tab_cycles;
    let table: serde_json::Value = serde_json::from_str(TAB).expect("the tab table parses");
    for case in table.as_array().expect("cases") {
        let snapshot = match case["model"].as_str().expect("model") {
            "window" => room_with_window(),
            "families" => furnished(),
            _ => {
                let mut one = furnished();
                let family = one.families["fam-table"].clone();
                one.families.cold_clear();
                one.families.cold_insert("fam-table".into(), family);
                one
            }
        };
        let selected: Vec<String> = case["selected"].as_array().expect("selected").iter().map(|id| id.as_str().expect("id").to_string()).collect();
        let mut preview = Preview::default();
        preview.running = case["running"].as_bool().expect("running");
        assert_eq!(tab_cycles(&snapshot, &selected, case["utility"].as_str().expect("utility"), &preview), case["cycles"].as_bool().expect("cycles"), "{case}");
    }
}

#[semio_framework_async_macros::async_test]
async fn escape_with_nothing_in_progress_deselects_so_that_tab_has_no_target_left() {
    let mut rig = Rig::plan("select", room_with_window());
    rig.selected = vec!["o-1".into()];
    let step = rig.send(ToolEvent::Escape);
    assert_eq!(step.pick.map(|pick| (pick.targets, pick.merge)), Some((Vec::new(), "replace")));
    assert!(step.mutations.is_empty());
}
//#endregion 🔖️Tab

#[semio_framework_async_macros::async_test]
async fn picking_a_group_member_follows_the_group_table() {
    let table: serde_json::Value = serde_json::from_str(include_str!("../👪️groups/🔣️.json")).expect("the group table");
    let strings = |value: &serde_json::Value| value.as_array().expect("a list").iter().map(|item| item.as_str().expect("text").to_string()).collect::<Vec<_>>();
    for case in table["cases"].as_array().expect("cases") {
        let mut snapshot = room();
        let group = &table["group"];
        snapshot.groups.cold_insert(group["id"].as_str().expect("id").into(), semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::Group { name: group["name"].as_str().expect("name").into(), members: strings(&group["members"]) });
        let mut rig = Rig::plan("select", snapshot);
        for step in case["steps"].as_array().expect("steps") {
            let at = |index: usize| step["at"][index].as_f64().expect("a coordinate");
            let answers = match step["do"].as_str().expect("an action") {
                "click" => vec![rig.down(at(0), at(1)), rig.up(at(0), at(1))],
                "double" => vec![rig.double(at(0), at(1))],
                "context" => vec![rig.context(at(0), at(1))],
                _ => vec![rig.escape()],
            };
            for pick in answers.into_iter().filter_map(|answer| answer.pick) {
                let mut ids: Vec<String> = pick.targets.into_iter().map(|(_, id)| id).collect();
                ids.sort();
                rig.selected = ids;
            }
        }
        assert_eq!((rig.selected.clone(), rig.entered.clone()), (strings(&case["selected"]), case["entered"].as_str().expect("entered").to_string()), "{}", case["name"]);
    }
}

#[semio_framework_async_macros::async_test]
async fn a_selection_is_read_through_its_groups_as_the_group_table_says() {
    let table: serde_json::Value = serde_json::from_str(include_str!("../👪️groups/🔣️.json")).expect("the group table");
    let strings = |value: &serde_json::Value| value.as_array().expect("a list").iter().map(|item| item.as_str().expect("text").to_string()).collect::<Vec<_>>();
    let mut snapshot = room();
    let group = &table["group"];
    snapshot.groups.cold_insert(group["id"].as_str().expect("id").into(), semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::Group { name: group["name"].as_str().expect("name").into(), members: strings(&group["members"]) });
    for case in table["reads"].as_array().expect("reads") {
        let found = semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::grouped(&snapshot, &strings(&case["selected"]), case["entered"].as_str().expect("entered"));
        assert_eq!(found, strings(&case["expected"]), "{}", case["name"]);
    }
}

//#region 🔖️Keys
const KEYS: &str = include_str!("../🎚️keys/🔣️.json");

#[semio_framework_async_macros::async_test]
async fn escape_takes_one_level_back_at_a_time_as_the_key_table_says() {
    let table: serde_json::Value = serde_json::from_str(KEYS).expect("the key table");
    let strings = |value: &serde_json::Value| value.as_array().expect("a list").iter().map(|item| item.as_str().expect("text").to_string()).collect::<Vec<_>>();
    for case in table["cases"].as_array().expect("cases") {
        let mut snapshot = room();
        let group = &table["group"];
        snapshot.groups.cold_insert(group["id"].as_str().expect("id").into(), semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::Group { name: group["name"].as_str().expect("name").into(), members: strings(&group["members"]) });
        let mut rig = Rig::plan(case["utility"].as_str().expect("utility"), snapshot);
        rig.entered = case["entered"].as_str().expect("entered").to_string();
        rig.selected = strings(&case["selected"]);
        for (index, step) in case["steps"].as_array().expect("steps").iter().enumerate() {
            let at = |axis: usize| step["at"][axis].as_f64().expect("a coordinate");
            let answer = match step["do"].as_str().expect("an action") {
                "down" => rig.down(at(0), at(1)),
                "up" => rig.up(at(0), at(1)),
                "move" => rig.mv(at(0), at(1)),
                "type" => rig.typed(step["line"].as_str().expect("line")),
                _ => rig.escape(),
            };
            if let Some(pick) = answer.pick.as_ref() {
                let mut ids: Vec<String> = pick.targets.iter().map(|(_, id)| id.clone()).collect();
                ids.sort();
                rig.selected = ids;
            }
            if step["do"] == "escape" {
                let label = format!("{} step {index}", case["name"]);
                assert!(answer.mutations.is_empty(), "{label}");
                assert_eq!(rig.preview.running, step["busy"].as_bool().expect("busy"), "{label}");
                assert_eq!(rig.entered, step["entered"].as_str().expect("entered"), "{label}");
                assert_eq!(rig.selected, strings(&step["selected"]), "{label}");
                assert_eq!(answer.arm.as_deref().unwrap_or(""), step["armed"].as_str().expect("armed"), "{label}");
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn a_height_typed_while_a_storey_top_is_dragged_in_a_section_sets_the_storey() {
    let mut rig = Rig::on("select", room(), Surface::Section { start: [0.0, 0.0], end: [8.0, 0.0] });
    rig.down(4.0, 3.0);
    let step = rig.typed("3.4");
    let ModelMutation::SetStoreyHeight(set) = only_mutation(&step) else { panic!("a set-storey-height") };
    assert_eq!((set.id.as_str(), set.height), ("st-ground", 3.4));
    assert!(rig.up(4.0, 3.0).mutations.is_empty(), "the release after a typed value writes nothing more");
}
//#endregion 🔖️Keys

//#region 🔖️Text
const TEXT: &str = include_str!("../🔤️text/🔣️.json");

#[semio_framework_async_macros::async_test]
async fn a_text_is_edited_where_it_stands_as_the_text_table_says() {
    use semio_s_artifact_bim_model_coordination::editor::bim::gestures::text;
    let table: serde_json::Value = serde_json::from_str(TEXT).expect("the text table");
    for case in table["cases"].as_array().expect("cases") {
        let mut rig = Rig::plan("text-note", room());
        let at = |value: &serde_json::Value| [value[0].as_f64().expect("x"), value[1].as_f64().expect("y")];
        let [x, y] = at(&table["note"]["position"]);
        rig.click(x, y);
        let id = rig.snapshot.text_notes.keys().next().cloned().expect("a note");
        let written = semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::apply_model_mutation(&rig.snapshot, &ModelMutation::SetTextNote(semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::leaves::set_text_note::SetTextNote { id: id.clone(), position: None, text: Some(table["note"]["text"].as_str().expect("text").into()), rotation: None, style: None })).expect("the text applies");
        let mut rig = Rig::plan("select", written);
        let [x, y] = at(&case["at"]);
        let step = rig.double(x, y);
        assert_eq!(step.edit.is_some(), case["open"].as_bool().expect("open"), "{case}");
        if let (Some(edit), Some(line)) = (step.edit, case["typed"].as_str()) {
            assert_eq!(edit.element, id, "{case}");
            if let Some(mutation) = text::commit(&rig.snapshot, &edit.element, line).expect("a note takes text") {
                rig.snapshot = semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::apply_model_mutation(&rig.snapshot, &mutation).expect("it applies");
            }
        }
        assert_eq!(rig.snapshot.text_notes[&id].text, case["text"].as_str().expect("text"), "{case}");
    }
}
//#endregion 🔖️Text


/// 🪓️ [`room`] seen through a section that runs west to east across it, two metres north of the south wall, looking north.
fn sectioned() -> Rig {
    let mut snapshot = room();
    let plane = semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::ViewPlane { start: Point2 { x: -1.0, y: 2.0 }, end: Point2 { x: 9.0, y: 2.0 } };
    let building = snapshot.storeys["st-ground"].building.clone();
    snapshot.views.cold_insert("v-across".into(), semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::View::through(&building, "Across", semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::ViewKind::Section, plane));
    let mut rig = Rig::on("select", snapshot, Surface::Section { start: [-1.0, 2.0], end: [9.0, 2.0] });
    rig.on_view = Some("v-across".into());
    rig
}

fn picked(step: &Step) -> Vec<&str> {
    step.pick.iter().flat_map(|pick| pick.targets.iter().map(|(_, id)| id.as_str())).collect()
}

#[semio_framework_async_macros::async_test]
async fn a_press_in_a_section_picks_the_element_of_the_drawing() {
    let mut rig = sectioned();
    assert_eq!(picked(&rig.context(9.0, 1.5)), ["w-east"], "a context menu picks what a click picks");
    assert_eq!(picked(&rig.down(9.0, 1.5)), ["w-east"], "the wall the plane cuts");
    rig.up(9.0, 1.5);
    rig.hidden = vec!["w-east".into()];
    assert!(!picked(&rig.down(9.0, 1.5)).contains(&"w-east"), "a hidden wall is not picked");
}

#[semio_framework_async_macros::async_test]
async fn a_selection_box_in_a_section_takes_what_it_surrounds_or_touches() {
    let mut rig = sectioned();
    rig.down(8.5, 4.0);
    rig.mv(9.5, -1.0);
    assert!(picked(&rig.up(9.5, -1.0)).contains(&"w-east"), "left to right takes what lies inside");
    let mut rig = sectioned();
    rig.down(9.05, 4.0);
    rig.mv(8.95, 1.0);
    assert!(picked(&rig.up(8.95, 1.0)).contains(&"w-east"), "right to left takes what it touches");
}

#[semio_framework_async_macros::async_test]
async fn a_click_on_a_storey_top_without_a_drag_picks_what_lies_there() {
    let mut rig = sectioned();
    rig.down(9.0, 2.99);
    let step = rig.up(9.0, 2.99);
    assert!(step.mutations.is_empty(), "the storey keeps its height");
    assert_eq!(picked(&step), ["w-east"]);
}

#[semio_framework_async_macros::async_test]
async fn an_idle_pointer_outlines_what_a_click_would_pick() {
    for mut rig in [sectioned(), Rig::plan("select", room())] {
        let at = if rig.on_view.is_some() { (9.0, 1.5) } else { (8.0, 2.0) };
        rig.mv(at.0, at.1);
        assert!(rig.shows(Shape::Path), "the element under the pointer is outlined");
        rig.mv(40.0, 40.0);
        assert!(!rig.shows(Shape::Path), "nothing under the pointer, nothing outlined");
        rig.selected = vec!["w-east".into()];
        rig.mv(at.0, at.1);
        assert!(!rig.shows(Shape::Path), "a selected element is lit already");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_click_on_a_slab_area_picks_the_slab_and_a_drag_from_there_boxes_without_moving_it() {
    let mut snapshot = room();
    let create = semio_s_artifact_bim_model_entities::editor::bim::entities::kind_of("slab").and_then(|row| row.create).expect("a creatable kind");
    let mutation = create(&snapshot, "slab-1", "st-ground", "Sample").expect("creates");
    snapshot = semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::apply_model_mutation(&snapshot, &mutation).expect("applies");
    let boundary = &snapshot.slabs["slab-1"].boundary;
    let (x, y) = boundary.iter().fold((0.0, 0.0), |(x, y), corner| (x + corner.x / boundary.len() as f64, y + corner.y / boundary.len() as f64));
    let mut rig = Rig::plan("select", snapshot.clone());
    rig.down(x, y);
    assert_eq!(rig.up(x, y).pick, Some(Pick { targets: vec![target("slab", "slab-1")], merge: "replace" }));
    rig.selected = vec!["slab-1".into()];
    rig.down(x, y);
    rig.mv(x + 1.0, y + 1.0);
    let boxed = rig.up(x + 1.0, y + 1.0);
    assert!(boxed.mutations.is_empty(), "a drag from an area is a box and moves nothing");
    assert_eq!(rig.snapshot, snapshot);
}

#[semio_framework_async_macros::async_test]
async fn a_repeated_click_goes_down_the_stack_and_a_modified_one_stays_on_what_is_selected() {
    let mut snapshot = room();
    for id in ["slab-1", "slab-2"] {
        let create = semio_s_artifact_bim_model_entities::editor::bim::entities::kind_of("slab").and_then(|row| row.create).expect("a creatable kind");
        let mutation = create(&snapshot, id, "st-ground", "Sample").expect("creates");
        snapshot = semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::apply_model_mutation(&snapshot, &mutation).expect("applies");
    }
    let boundary = &snapshot.slabs["slab-1"].boundary;
    let (x, y) = boundary.iter().fold((0.0, 0.0), |(x, y), corner| (x + corner.x / boundary.len() as f64, y + corner.y / boundary.len() as f64));
    let mut rig = Rig::plan("select", snapshot.clone());
    let shift = Modifiers { shift: true, ctrl: false, alt: false, meta: false };
    let ctrl = Modifiers { shift: false, ctrl: true, alt: false, meta: false };
    for (selected, modifiers, picked) in [(None, Modifiers::default(), "slab-1"), (Some("slab-1"), Modifiers::default(), "slab-2"), (Some("slab-2"), Modifiers::default(), "slab-1"), (Some("slab-2"), shift, "slab-1"), (Some("slab-2"), ctrl, "slab-2")] {
        rig.selected = selected.into_iter().map(str::to_string).collect();
        rig.send(ToolEvent::Down(rig.pointer(x, y, modifiers)));
        let step = rig.send(ToolEvent::Up(rig.pointer(x, y, modifiers)));
        assert_eq!(step.pick.map(|pick| pick.targets), Some(vec![target("slab", picked)]), "{selected:?} {modifiers:?}");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_line_typed_with_no_tool_active_is_refused_instead_of_being_ignored() {
    let mut rig = Rig::plan("select", room());
    for line in ["3, 4", "@4<0", "12", "wand"] {
        let step = rig.typed(line);
        assert_eq!(step.refused, Some(semio_s_artifact_bim_model_gestures::editor::bim::gestures::NONE_ACTIVE), "{line}");
        assert!(step.mutations.is_empty() && step.pick.is_none(), "{line}: nothing is written or selected");
    }
    assert!(rig.typed("").refused.is_none(), "an empty line only finishes");
}
