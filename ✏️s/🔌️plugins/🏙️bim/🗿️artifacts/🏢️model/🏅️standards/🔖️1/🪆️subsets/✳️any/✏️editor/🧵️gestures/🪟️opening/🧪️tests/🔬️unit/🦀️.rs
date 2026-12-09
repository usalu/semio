use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::Style;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::OpeningKind;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::{Step, REJECTED, TYPE_MISSING};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::{axis_length, axis_point_at, axis_tangent_at, project, P};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::{Pointer, Tool, ToolContext, ToolEvent};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::{Mark, Preview};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::thickness_of;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Axis;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{ModelSnapshot, Opening};
use semio_s_artifact_bim_model_coordination::editor::bim::gestures::opening::{VOID_WIDTH, VOID_HEIGHT, nearest_host, fitted_offset, HostHit, HostIndex};
use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::Shape;
use semio_s_artifact_bim_model_bim::editor::bim::fixture::{lattice, room, Rig};

fn created(step: &Step) -> &semio_s_artifact_bim_model_mut_any_175::standards::v1::subsets::any::schema::mutations::create_opening::CreateOpening {
    match step.mutations.as_slice() {
        [ModelMutation::CreateOpening(create)] => create,
        other => panic!("one create-opening expected, got {other:?}"),
    }
}

#[semio_framework_async_macros::async_test]
async fn a_window_stands_on_the_hovered_wall_at_the_foot_of_the_pointer() {
    let mut rig = Rig::plan("window", room());
    rig.mv(2.0, 0.05);
    assert!(rig.shows(Shape::Path), "the cut ghost follows the pointer");
    let step = rig.down(2.0, 0.05);
    let create = created(&step);
    assert_eq!((create.opening.host.as_str(), create.opening.offset, create.opening.flip_facing), ("w-south", 2.0, false));
    assert_eq!(create.opening.kind, OpeningKind::Window { window_type: "win-12".into() });
    let step = Rig::plan("window", room()).down(2.0, -0.05);
    assert!(created(&step).opening.flip_facing, "the pointer on the right of the travel faces the opening to the right");
}

#[semio_framework_async_macros::async_test]
async fn the_opening_is_kept_inside_its_host_and_clear_of_its_neighbours() {
    let mut rig = Rig::plan("window", room());
    let step = rig.down(0.2, 0.0);
    assert_eq!(created(&step).opening.offset, 0.6, "near the corner the centre is pushed in by half the width");
    let overlap = rig.down(0.9, 0.0);
    assert!(overlap.mutations.is_empty() && overlap.refused == Some(REJECTED), "the second window would overlap the first");
    assert!(rig.preview.marks.iter().any(|mark| mark.style == Style::Warning), "the ghost warns");
}

#[semio_framework_async_macros::async_test]
async fn away_from_every_wall_nothing_happens() {
    let mut rig = Rig::plan("window", room());
    let step = rig.down(4.0, 3.0);
    assert!(step.mutations.is_empty() && step.refused.is_none());
    assert!(rig.preview.marks.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn a_door_a_void_and_a_missing_type() {
    let step = Rig::plan("door", room()).down(3.0, 0.0);
    assert_eq!(created(&step).opening.kind, OpeningKind::Door { door_type: "door-09".into() });
    let step = Rig::plan("opening", room()).down(3.0, 6.0);
    let create = created(&step);
    assert_eq!((create.opening.host.as_str(), create.opening.kind.clone()), ("w-north", OpeningKind::Void { width: VOID_WIDTH, height: VOID_HEIGHT }));
    let mut snapshot = room();
    snapshot.window_types.cold_clear();
    assert_eq!(Rig::plan("window", snapshot).down(3.0, 0.0).refused, Some(TYPE_MISSING));
}

#[semio_framework_async_macros::async_test]
async fn the_host_search_prefers_the_closest_wall_and_fits_offsets() {
    let snapshot = room();
    let hit = nearest_host(&snapshot, "st-ground", [7.9, 0.1], 0.08).expect("the south and east walls meet near the corner");
    assert!(hit.host == "w-south" || hit.host == "w-east");
    assert_eq!(nearest_host(&snapshot, "st-first", [4.0, 0.0], 0.08), None, "another storey has no host here");
    assert_eq!(fitted_offset(2.0, 1.2, 0.1), Some(0.6));
    assert_eq!(fitted_offset(1.0, 1.2, 0.5), None);
}

fn same_host(a: Option<HostHit>, b: Option<HostHit>) -> bool {
    a.map(|hit| (hit.host, hit.offset, hit.side, hit.length, hit.thickness)) == b.map(|hit| (hit.host, hit.offset, hit.side, hit.length, hit.thickness))
}

#[semio_framework_async_macros::async_test]
async fn the_host_index_finds_the_host_the_scan_finds() {
    for (name, snapshot) in [("room", room()), ("lattice", lattice(8, 6))] {
        for storey in ["st-ground", "st-first"] {
            let index = HostIndex::of(&snapshot, storey);
            for reach in [0.02, 0.1, 0.6] {
                for step_x in -8..=36 {
                    for step_y in -8..=28 {
                        let at = [step_x as f64 * 0.31 + 0.011, step_y as f64 * 0.29 - 0.013];
                        assert!(same_host(index.nearest(at, reach, false).0, nearest_host(&snapshot, storey, at, reach)), "{name} {storey} reach {reach} at {at:?}");
                    }
                }
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn a_hover_visits_the_same_few_hosts_whatever_the_size_of_the_storey() {
    let visits = |columns: usize, rows: usize| {
        let snapshot = lattice(columns, rows);
        let index = HostIndex::of(&snapshot, "st-ground");
        [[1.0, 0.05], [5.0, 4.02], [9.0, 8.0], [0.0, 0.0]].iter().map(|at| index.nearest(*at, 0.08, false).1.visited).max().unwrap_or(0)
    };
    let (small, large) = (visits(10, 5), visits(100, 50));
    assert!(large <= small + 8 && large <= 32, "visited {small} hosts among 50 walls and {large} among 5000");
}

#[semio_framework_async_macros::async_test]
async fn the_ghost_turns_to_a_warning_exactly_where_the_model_would_refuse_the_opening() {
    use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::accepts_on;
    use semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::mutations::placement::{occupants, placement_issue_among};
    let mut snapshot = room();
    snapshot.openings.cold_insert("o-1".into(), Opening { host: "w-south".into(), kind: OpeningKind::Window { window_type: "win-12".into() }, offset: 2.0, sill_override: None, width: None, height: None, flip_hand: false, flip_facing: false, reveal_depth: None, reveal_material: None, name: "Opening 1".into() });
    snapshot.openings.cold_insert("o-2".into(), Opening { host: "w-south".into(), kind: OpeningKind::Void { width: 1.0, height: 2.1 }, offset: 5.5, sill_override: None, width: None, height: None, flip_hand: false, flip_facing: false, reveal_depth: None, reveal_material: None, name: "Opening 2".into() });
    let length = axis_length(&snapshot.walls["w-south"].axis);
    let held = occupants(&snapshot, None, "w-south");
    assert_eq!(held.len(), 2);
    for kind in [OpeningKind::Window { window_type: "win-12".into() }, OpeningKind::Door { door_type: "door-09".into() }, OpeningKind::Void { width: 1.0, height: 2.1 }] {
        let width = match &kind {
            OpeningKind::Window { .. } => 1.2,
            OpeningKind::Door { .. } => 0.9,
            OpeningKind::Void { width, .. } => *width,
        };
        for step in -4..=((length * 20.0) as i32 + 4) {
            let offset = step as f64 * 0.05;
            let opening = Opening { host: "w-south".into(), kind: kind.clone(), offset, sill_override: None, width: None, height: None, flip_hand: false, flip_facing: false, reveal_depth: None, reveal_material: None, name: "Opening 3".into() };
            let accepted = accepts_on(&snapshot, &ModelMutation::CreateOpening(semio_s_artifact_bim_model_mut_any_175::standards::v1::subsets::any::schema::mutations::create_opening::CreateOpening { id: "probe".into(), opening }));
            assert_eq!(placement_issue_among(&held, length, offset, width).is_none(), accepted, "{kind:?} at {offset}");
        }
    }
}
