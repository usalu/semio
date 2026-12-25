use super::{door_at, door_between, door_click, ApertureKind, DRAW_DOOR_UTILITY};
use crate::building::{Boundary, Building, Refusal};
use crate::geometry::{P2, P3};
use crate::plan;
use crate::session::{self, Phase, Pointer, Tool};
use crate::transient::EnergyModelWindowTransient as State;
use semio_ui_locale::Locale;
use serde_json::Value;

fn law() -> Value {
    serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).expect("the door fixture is json")
}

fn number(value: &Value) -> f64 {
    value.as_f64().expect("a number")
}

fn outline(value: &Value) -> Vec<P2> {
    value.as_array().expect("points").iter().map(|point| [number(&point[0]), number(&point[1])]).collect()
}

fn zone(before: &Building, footprint: &Value) -> Building {
    plan::draw_zone(before, &outline(footprint), 0.0, number(&law()["height"]), None, Locale::En).expect("a valid zone")
}

fn front(building: &Building) -> u32 {
    building.faces[0].id
}

fn point(building: &Building, wall: u32, local: &Value) -> P3 {
    let (frame, _, bounds) = plan::wall_frame(building, wall).expect("a wall");
    frame.lift([bounds.min[0] + number(&local[0]), bounds.min[1] + number(&local[1])])
}

fn rect_of(building: &Building, wall: u32, kind: ApertureKind) -> [f64; 4] {
    let (frame, _, bounds) = plan::wall_frame(building, wall).expect("a wall");
    let opening = building.apertures_of(wall).find(|opening| opening.kind == kind).expect("an opening");
    let flat = frame.flatten(&opening.ring);
    let low = |axis: usize| flat.iter().fold(f64::INFINITY, |found, corner| found.min(corner[axis])) - bounds.min[axis];
    let high = |axis: usize| flat.iter().fold(f64::NEG_INFINITY, |found, corner| found.max(corner[axis])) - bounds.min[axis];
    [low(0), low(1), high(0), high(1)]
}

fn assert_rect(found: [f64; 4], expected: &Value, name: &Value) {
    assert!((0..4).all(|index| (found[index] - number(&expected[index])).abs() < 1e-6), "{name}: {found:?} != {expected}");
}

#[test]
fn typed_clicked_and_dragged_doors_match_the_fixture() {
    let law = law();
    let building = zone(&Building::default(), &law["footprint"]);
    let wall = front(&building);
    for case in law["typed"].as_array().unwrap() {
        let after = door_at(&building, wall, number(&case["width"]), number(&case["height"]), number(&case["sill"]), case["offset"].as_f64(), Locale::En).expect("a door");
        assert_rect(rect_of(&after, wall, ApertureKind::Door), &case["rect"], &case["name"]);
    }
    for case in law["clicked"].as_array().unwrap() {
        let after = door_click(&building, wall, point(&building, wall, &case["at"]), Locale::En).expect("a door");
        assert_rect(rect_of(&after, wall, ApertureKind::Door), &case["rect"], &case["name"]);
    }
    for case in law["dragged"].as_array().unwrap() {
        let after = door_between(&building, wall, point(&building, wall, &case["from"]), point(&building, wall, &case["to"]), Locale::En).expect("a door");
        assert_rect(rect_of(&after, wall, ApertureKind::Door), &case["rect"], &case["name"]);
    }
}

#[test]
fn a_door_is_refused_over_a_window_and_outside_its_wall() {
    let law = law();
    let empty = zone(&Building::default(), &law["footprint"]);
    let wall = front(&empty);
    let window = &law["window"];
    let glazed = plan::window_at(&empty, wall, number(&window["width"]), number(&window["height"]), number(&window["sill"]), None, Locale::En).expect("a window");
    for case in law["refused"].as_array().unwrap() {
        let refused = door_at(&glazed, wall, number(&case["width"]), number(&case["height"]), number(&case["sill"]), case["offset"].as_f64(), Locale::En).expect_err("a refusal");
        assert_eq!(refused.code(), case["code"].as_str().unwrap(), "{}", case["name"]);
        for locale in [Locale::En, Locale::De] {
            assert!(!refused.message(locale).is_empty());
        }
    }
}

#[test]
fn a_window_ratio_keeps_the_door() {
    let law = law();
    let empty = zone(&Building::default(), &law["footprint"]);
    let wall = front(&empty);
    let ratio = &law["ratio"];
    let door = door_at(&empty, wall, number(&ratio["door"]["width"]), number(&ratio["door"]["height"]), 0.0, ratio["door"]["offset"].as_f64(), Locale::En).expect("a door");
    let after = plan::window_ratio(&door, &[wall], number(&ratio["ratio"]), number(&ratio["sill"]), Locale::En).expect("a window beside the door");
    assert_eq!(after.apertures_of(wall).count(), 2);
    assert_rect(rect_of(&after, wall, ApertureKind::Window), &ratio["windowRect"], &ratio["ratio"]);
}

#[test]
fn an_interzone_pair_carries_openings_on_one_side() {
    let law = law();
    let both = zone(&zone(&Building::default(), &law["footprint"]), &law["beside"]);
    let matched = plan::match_zones(&both).building;
    let (wall, partner) = matched.faces.iter().find_map(|face| match face.boundary { Boundary::Interzone(partner) => Some((face.id, partner)), _ => None }).expect("a shared wall");
    let first = door_at(&matched, wall, 0.9, 2.1, 0.0, None, Locale::En).expect("a door on one side");
    assert_eq!(door_at(&first, partner, 0.9, 2.1, 0.0, Some(0.1), Locale::En).expect_err("the other side is refused"), Refusal::PairedOpenings);
}

#[test]
fn the_door_tool_places_a_default_door_on_a_click_and_a_drawn_one_on_a_drag() {
    let law = law();
    let building = zone(&Building::default(), &law["footprint"]);
    let wall = front(&building);
    let tool = Tool::of(Some(DRAW_DOOR_UTILITY));
    assert_eq!(tool, Tool::DrawDoor);
    let gesture = |from: &Value, to: &Value| {
        let sample = |local: &Value| Pointer { at: point(&building, wall, local), units_per_pixel: 0.001, free: true };
        let down = session::advance(&State::default(), &building, tool, &[wall], Phase::Down, sample(from), Locale::En);
        session::advance(&down.state, &building, tool, &[wall], Phase::Up, sample(to), Locale::En).commit.expect("a door")
    };
    let clicked = &law["clicked"][0];
    assert_rect(rect_of(&gesture(&clicked["at"], &clicked["at"]), wall, ApertureKind::Door), &clicked["rect"], &clicked["name"]);
    let dragged = &law["dragged"][1];
    assert_rect(rect_of(&gesture(&dragged["from"], &dragged["to"]), wall, ApertureKind::Door), &dragged["rect"], &dragged["name"]);
}
