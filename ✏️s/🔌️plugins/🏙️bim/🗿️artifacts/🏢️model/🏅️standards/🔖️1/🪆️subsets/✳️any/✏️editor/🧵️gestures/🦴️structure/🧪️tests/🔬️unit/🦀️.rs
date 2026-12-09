use semio_s_artifact_bim_model_bim::editor::bim::fixture::{room, Rig};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::{Modifiers, Step, ToolEvent, REJECTED};
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::StructuralLocation;
use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::Shape;

const CLOSE: f64 = 1e-9;

fn station_of(location: &StructuralLocation) -> f64 {
    match location {
        StructuralLocation::Point { station } => *station,
        other => panic!("a point location expected, got {other:?}"),
    }
}

fn shifted(rig: &mut Rig, x: f64, y: f64) -> Step {
    let event = ToolEvent::Down(rig.pointer(x, y, Modifiers { shift: true, ..Modifiers::default() }));
    rig.send(event)
}

#[semio_framework_async_macros::async_test]
async fn a_click_on_a_wall_fixes_a_support_at_the_station_of_the_click() {
    let mut rig = Rig::plan("support", room());
    let step = rig.down(2.0, 0.0);
    let [ModelMutation::CreateSupport(create)] = step.mutations.as_slice() else { panic!("one create-support expected, got {:?}", step.mutations) };
    let support = &create.support;
    assert_eq!(support.member, "w-south");
    assert!((station_of(&support.location) - 0.25).abs() < CLOSE, "two of the eight metres of the south wall: {:?}", support.location);
    assert_eq!((support.restraints.x, support.restraints.y, support.restraints.z, support.restraints.rx, support.restraints.ry, support.restraints.rz), (true, true, true, true, true, true));
    assert_eq!((support.offset.x, support.offset.y, support.offset.z), (0.0, 0.0, 0.0));
    assert!(rig.snapshot.supports.contains_key(&create.id), "the central applier stored the support");
}

#[semio_framework_async_macros::async_test]
async fn shift_pins_the_support_by_freeing_its_rotations() {
    let mut rig = Rig::plan("support", room());
    let step = shifted(&mut rig, 6.0, 0.0);
    let [ModelMutation::CreateSupport(create)] = step.mutations.as_slice() else { panic!("one create-support expected, got {:?}", step.mutations) };
    let restraints = &create.support.restraints;
    assert_eq!((restraints.x, restraints.y, restraints.z, restraints.rx, restraints.ry, restraints.rz), (true, true, true, false, false, false));
    assert!((station_of(&create.support.location) - 0.75).abs() < CLOSE);
}

#[semio_framework_async_macros::async_test]
async fn the_pick_reaches_eight_pixels_and_the_nearest_member_wins() {
    let mut rig = Rig::plan("support", room());
    let near = rig.down(3.0, 0.07);
    assert!(matches!(near.mutations.as_slice(), [ModelMutation::CreateSupport(_)]), "seven centimetres is inside the pick reach of eight pixels");
    let far = rig.down(3.0, 0.09);
    assert!(far.mutations.is_empty() && far.refused == Some(REJECTED), "nine centimetres is outside it: {far:?}");
    let corner = rig.down(0.01, 0.0);
    let [ModelMutation::CreateSupport(create)] = corner.mutations.as_slice() else { panic!("one create-support expected, got {:?}", corner.mutations) };
    assert!(create.support.member == "w-south" || create.support.member == "w-west", "the corner belongs to one of the two walls that meet there");
}

#[semio_framework_async_macros::async_test]
async fn away_from_every_member_the_click_is_refused_and_nothing_is_written() {
    for utility in ["support", "load-point", "load-line", "load-area"] {
        let mut rig = Rig::plan(utility, room());
        let step = rig.down(4.0, 3.0);
        assert!(step.mutations.is_empty() && step.refused == Some(REJECTED), "{utility}: {step:?}");
        assert_eq!(rig.snapshot.supports.keys().count() + rig.snapshot.loads.keys().count() + rig.snapshot.load_cases.keys().count(), 0, "{utility} wrote nothing");
    }
}

#[semio_framework_async_macros::async_test]
async fn the_first_load_creates_the_gravity_case_and_every_later_load_reuses_it() {
    let mut rig = Rig::plan("load-point", room());
    let first = rig.down(2.0, 0.0);
    let [ModelMutation::CreateLoadCase(case), ModelMutation::CreateLoad(load)] = first.mutations.as_slice() else { panic!("a load case and a load expected, got {:?}", first.mutations) };
    assert_eq!((case.load_case.category.as_str(), case.load_case.factor), ("gravity", 1.0));
    assert_eq!(load.load.load_case, case.id);
    assert_eq!(load.load.member, "w-south");
    assert!((station_of(&load.load.location) - 0.25).abs() < CLOSE);
    assert_eq!((load.load.force.x, load.load.force.y, load.load.force.z), (0.0, 0.0, -1000.0), "a kilonewton pointing down");
    assert_eq!((load.load.moment.x, load.load.moment.y, load.load.moment.z), (0.0, 0.0, 0.0));
    let second = rig.down(6.0, 0.0);
    let [ModelMutation::CreateLoad(again)] = second.mutations.as_slice() else { panic!("one load expected, got {:?}", second.mutations) };
    assert_eq!(again.load.load_case, case.id, "the existing case is reused");
    assert_eq!((rig.snapshot.load_cases.keys().count(), rig.snapshot.loads.keys().count()), (1, 2));
}

#[semio_framework_async_macros::async_test]
async fn a_line_load_waits_for_its_second_click_and_orders_the_stations() {
    let mut rig = Rig::plan("load-line", room());
    rig.mv(6.0, 0.0);
    let first = rig.down(6.0, 0.0);
    assert!(first.mutations.is_empty() && first.refused.is_none(), "the first click only keeps its station: {first:?}");
    rig.mv(2.0, 0.0);
    assert!(rig.shows(Shape::Path) && rig.shows(Shape::Dot), "a ghost line runs from the kept station to the pointer");
    let second = rig.down(2.0, 0.0);
    let [ModelMutation::CreateLoadCase(_), ModelMutation::CreateLoad(load)] = second.mutations.as_slice() else { panic!("a load case and a load expected, got {:?}", second.mutations) };
    let StructuralLocation::Line { start, end } = load.load.location else { panic!("a line location expected, got {:?}", load.load.location) };
    assert!((start - 0.25).abs() < CLOSE && (end - 0.75).abs() < CLOSE, "the lower station comes first whichever was clicked first: {start} {end}");
}

#[semio_framework_async_macros::async_test]
async fn a_line_load_refuses_a_second_click_on_another_member_or_at_the_same_station() {
    let mut other = Rig::plan("load-line", room());
    other.down(2.0, 0.0);
    let step = other.down(8.0, 3.0);
    assert!(step.mutations.is_empty() && step.refused == Some(REJECTED), "the east wall is not the south wall: {step:?}");
    let mut same = Rig::plan("load-line", room());
    same.down(2.0, 0.0);
    let step = same.down(2.0, 0.0);
    assert!(step.mutations.is_empty() && step.refused == Some(REJECTED), "a line needs two distinct stations: {step:?}");
    assert_eq!(same.snapshot.loads.keys().count(), 0);
}

#[semio_framework_async_macros::async_test]
async fn escape_drops_the_kept_station_and_the_ghost_line() {
    let mut rig = Rig::plan("load-line", room());
    rig.down(2.0, 0.0);
    rig.mv(5.0, 0.0);
    assert!(rig.shows(Shape::Path));
    rig.escape();
    rig.mv(5.0, 0.0);
    assert!(rig.shows(Shape::Dot) && !rig.shows(Shape::Path), "only the handle under the pointer remains");
    let step = rig.down(6.0, 0.0);
    assert!(step.mutations.is_empty(), "the next click starts a new line instead of finishing the old one");
}

#[semio_framework_async_macros::async_test]
async fn an_area_load_covers_the_whole_wall() {
    let mut rig = Rig::plan("load-area", room());
    let step = rig.down(8.0, 3.0);
    let [ModelMutation::CreateLoadCase(_), ModelMutation::CreateLoad(load)] = step.mutations.as_slice() else { panic!("a load case and a load expected, got {:?}", step.mutations) };
    assert_eq!((load.load.member.as_str(), &load.load.location), ("w-east", &StructuralLocation::Area));
}

#[semio_framework_async_macros::async_test]
async fn the_pointer_shows_a_handle_before_any_click_and_nothing_once_it_is_lost() {
    let mut rig = Rig::plan("support", room());
    rig.mv(2.0, 0.0);
    assert!(rig.shows(Shape::Dot) && !rig.shows(Shape::Path));
    rig.send(ToolEvent::Lost);
    assert!(rig.preview.marks.is_empty(), "a lost pointer leaves no handle behind");
}
