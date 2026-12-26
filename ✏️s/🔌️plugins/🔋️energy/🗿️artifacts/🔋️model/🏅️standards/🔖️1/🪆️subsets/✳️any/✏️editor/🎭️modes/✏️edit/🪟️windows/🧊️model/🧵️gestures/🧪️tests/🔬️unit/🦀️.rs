use super::building::{Boundary, Building, Edit, Refusal};
use super::geometry::{self, P2};
use super::plan::{self, Targets};
use super::session::{self, Phase, Pointer, Tool};
use crate::model::SurfaceClass;
use crate::transient::EnergyModelWindowTransient as State;
use semio_ui_locale::Locale;
use serde_json::Value;

fn law() -> Value {
    serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).expect("the gesture fixture is json")
}

fn number(value: &Value) -> f64 {
    value.as_f64().expect("a number")
}

fn outline(value: &Value) -> Vec<P2> {
    value.as_array().expect("points").iter().map(|point| [number(&point[0]), number(&point[1])]).collect()
}

fn zone(before: &Building, footprint: &Value, base: f64, height: f64) -> Building {
    plan::draw_zone(before, &outline(footprint), base, height, None, Locale::En).expect("a valid zone")
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn a_drawn_zone_is_a_closed_outward_prism() {
    for case in law()["draw"].as_array().unwrap() {
        let base = number(&case["base"]);
        let building = zone(&Building::default(), &case["footprint"], base, number(&case["height"]));
        let walls: Vec<f64> = building.faces.iter().filter(|face| face.class == SurfaceClass::ExteriorWall).map(|face| geometry::area(&face.ring)).collect();
        let expected: Vec<f64> = case["wallAreas"].as_array().unwrap().iter().map(number).collect();
        let mut sorted = (walls.clone(), expected.clone());
        sorted.0.sort_by(f64::total_cmp);
        sorted.1.sort_by(f64::total_cmp);
        assert!(sorted.0.len() == sorted.1.len() && sorted.0.iter().zip(&sorted.1).all(|(a, b)| close(*a, *b)), "{}: {walls:?} != {expected:?}", case["name"]);
        assert!(close(building.zones[0].volume, number(&case["volume"])), "{}", case["name"]);
        assert!(close(building.enclosed(building.zones[0].id), number(&case["volume"])), "{}: the faces enclose the volume with outward normals", case["name"]);
        for face in &building.faces {
            let normal = geometry::normal(&face.ring).unwrap();
            let outward = geometry::sub(geometry::centre(&face.ring), geometry::centre(&building.faces.iter().flat_map(|face| face.ring.clone()).collect::<Vec<_>>()));
            if face.class != SurfaceClass::ExteriorWall || case["name"] != "l shape" { assert!(geometry::dot(normal, outward) > 0.0, "{}: {} faces inward", case["name"], face.name); }
        }
        let floor = building.faces.iter().find(|face| face.class == SurfaceClass::Floor).unwrap();
        assert_eq!(floor.boundary, if base <= 0.0 { Boundary::Ground } else { Boundary::Outdoor }, "{}", case["name"]);
        assert!(building.faces.iter().any(|face| face.class == SurfaceClass::Roof && face.boundary == Boundary::Outdoor));
    }
}

#[test]
fn invalid_footprints_are_refused_with_a_localized_reason() {
    for case in law()["refusedFootprints"].as_array().unwrap() {
        let before = case.get("beside").map_or_else(Building::default, |beside| zone(&Building::default(), beside, 0.0, 3.0));
        let refusal = plan::draw_zone(&before, &outline(&case["footprint"]), 0.0, number(&case["height"]), None, Locale::En).expect_err("refused");
        assert_eq!(refusal.code(), case["code"].as_str().unwrap(), "{}", case["name"]);
        assert_ne!(refusal.message(Locale::En), refusal.message(Locale::De));
    }
    assert!(Refusal::ALL.iter().all(|refusal| refusal.message(Locale::En) != refusal.message(Locale::De)));
}

#[test]
fn a_drawn_zone_spells_one_zone_and_its_faces() {
    let building = zone(&Building::default(), &law()["draw"][0]["footprint"], 0.0, 3.0);
    let edits = building.edits(&Building::default());
    assert!(matches!(edits[0], Edit::CreateZone(_)));
    assert_eq!(edits.iter().filter(|edit| matches!(edit, Edit::CreateFace(_))).count(), 6);
    assert_eq!(edits.len(), 7);
    let names: std::collections::BTreeSet<&str> = building.faces.iter().map(|face| face.name.as_str()).collect();
    assert_eq!(names.len(), 6);
    let german = plan::draw_zone(&building, &[[10.0, 0.0], [12.0, 0.0], [12.0, 2.0]], 0.0, 3.0, None, Locale::De).unwrap();
    assert!(german.faces.iter().any(|face| face.name == "Zone 2 Wand 1"));
}

#[test]
fn typed_windows_stay_inside_their_wall() {
    let law = law();
    let windows = &law["windows"];
    let building = zone(&Building::default(), &windows["footprint"], 0.0, number(&windows["height"]));
    let wall = building.faces[0].id;
    for case in windows["cases"].as_array().unwrap() {
        let offset = case["offset"].as_f64();
        let outcome = plan::window_at(&building, wall, number(&case["width"]), number(&case["height"]), number(&case["sill"]), offset, Locale::En);
        match case.get("code") {
            Some(code) => assert_eq!(outcome.expect_err("refused").code(), code.as_str().unwrap(), "{}", case["name"]),
            None => {
                let after = outcome.expect("placed");
                let (frame, outline, _) = plan::wall_frame(&after, wall).unwrap();
                let placed = frame.flatten(&after.apertures[0].ring);
                let rect = geometry::Rect::around(&placed);
                let expected: Vec<f64> = case["rect"].as_array().unwrap().iter().map(number).collect();
                assert!(close(rect.min[0], expected[0]) && close(rect.min[1], expected[1]) && close(rect.max[0], expected[2]) && close(rect.max[1], expected[3]), "{}: {rect:?}", case["name"]);
                assert!(geometry::contains(&outline, &placed));
                assert!(geometry::dot(geometry::normal(&after.apertures[0].ring).unwrap(), frame.n) > 0.99, "a window faces like its wall");
                assert_eq!(plan::window_at(&after, wall, number(&case["width"]), number(&case["height"]), number(&case["sill"]), offset, Locale::En), Err(Refusal::WindowOverlaps));
            }
        }
    }
}

#[test]
fn a_ratio_covers_that_share_of_the_wall_and_replaces_its_windows() {
    let law = law();
    let windows = &law["windows"];
    let building = zone(&Building::default(), &windows["footprint"], 0.0, number(&windows["height"]));
    let wall = building.faces[0].id;
    let glazed = plan::window_at(&building, wall, 1.0, 1.0, 1.0, Some(0.2), Locale::En).unwrap();
    for case in windows["ratios"].as_array().unwrap() {
        let outcome = plan::window_ratio(&glazed, &[wall], number(&case["ratio"]), number(&case["sill"]), Locale::En);
        match case.get("code") {
            Some(code) => assert_eq!(outcome.expect_err("refused").code(), code.as_str().unwrap()),
            None => {
                let after = outcome.expect("sized");
                let placed: Vec<_> = after.apertures_of(wall).collect();
                assert_eq!(placed.len(), 1);
                assert!(close(placed[0].area, number(&case["area"])), "{} != {}", placed[0].area, case["area"]);
                assert!(after.edits(&glazed).iter().any(|edit| matches!(edit, Edit::RemoveWindow(_))));
            }
        }
    }
}

#[test]
fn a_pushed_wall_keeps_the_zone_closed_and_updates_its_volume() {
    for case in law()["moves"].as_array().unwrap() {
        let mut building = zone(&Building::default(), &case["footprint"], 0.0, number(&case["height"]));
        for (index, face) in building.faces.iter_mut().enumerate() { face.id = index as u32 + 2; }
        building.zones[0].id = 1;
        for face in &mut building.faces { face.zone = 1; }
        let targets = Targets { faces: vec![building.faces[case["wall"].as_u64().unwrap() as usize].id], ..Targets::default() };
        let delta: Vec<f64> = case["delta"].as_array().unwrap().iter().map(number).collect();
        let after = plan::move_by(&building, &targets, [delta[0], delta[1], delta[2]]).expect("a valid push");
        assert!(close(after.enclosed(1), number(&case["volume"])), "{}", case["name"]);
        let floor = after.faces.iter().find(|face| face.class == SurfaceClass::Floor).unwrap();
        assert!(close(geometry::area(&floor.ring), number(&case["area"])), "{}", case["name"]);
        for point in outline(&case["moved"]) { assert!(floor.ring.iter().any(|corner| geometry::apart([corner[0], corner[1]], point) < 1e-6), "{}: no corner at {point:?}", case["name"]); }
        assert!(after.edits(&building).iter().any(|edit| matches!(edit, Edit::Volume { volume, .. } if close(*volume, number(&case["volume"])))));
    }
}

#[test]
fn a_corner_drag_keeps_every_face_flat_and_refuses_a_crossing() {
    let building = zone(&Building::default(), &law()["draw"][0]["footprint"], 0.0, 3.0);
    let wall = building.faces[0].id;
    let after = plan::move_corner(&building, wall, 1, [1.0, -1.0, 0.0]).expect("a corner moves");
    for face in &after.faces {
        let frame = geometry::Frame::of(&face.ring).unwrap();
        assert!(face.ring.iter().all(|point| frame.height(*point).abs() < 1e-9), "{} stays flat", face.name);
    }
    assert_eq!(plan::move_corner(&building, wall, 1, [-3.0, 6.0, 0.0]), Err(Refusal::SelfIntersecting));
    assert_eq!(plan::move_corner(&building, wall, 9, [1.0, 0.0, 0.0]), Err(Refusal::NoSuchCorner));
    assert_eq!(plan::move_by(&building, &Targets { faces: vec![building.faces[1].id], ..Targets::default() }, [-7.0, 0.0, 0.0]), Err(Refusal::SelfIntersecting), "a wall pushed through the opposite one turns the zone inside out");
    let raised = plan::move_corner(&building, wall, 2, [0.0, 0.0, 1.0]).expect("the roof level rises");
    assert!(close(raised.enclosed(raised.zones[0].id), 80.0));
}

#[test]
fn a_moved_zone_carries_its_windows_and_a_moved_window_stays_on_its_wall() {
    let building = zone(&Building::default(), &law()["draw"][0]["footprint"], 0.0, 3.0);
    let wall = building.faces[0].id;
    let glazed = plan::window_at(&building, wall, 2.0, 1.0, 1.0, None, Locale::En).unwrap();
    let window = glazed.apertures[0].id;
    let moved = plan::move_by(&glazed, &Targets { zones: vec![glazed.zones[0].id], ..Targets::default() }, [2.0, 1.0, 0.0]).unwrap();
    assert!(close(moved.apertures[0].ring[0][0], glazed.apertures[0].ring[0][0] + 2.0) && close(moved.apertures[0].ring[0][1], 1.0));
    let slid = plan::move_by(&glazed, &Targets { windows: vec![window], ..Targets::default() }, [40.0, 0.0, 0.0]).unwrap();
    let right = slid.apertures[0].ring.iter().map(|point| point[0]).fold(f64::NEG_INFINITY, f64::max);
    assert!(close(right, 5.0), "a window stops at its wall's edge, got {right}");
}

#[test]
fn matching_pairs_the_shared_area_and_grounds_the_floors() {
    for case in law()["matches"].as_array().unwrap() {
        let mut building = Building::default();
        for footprint in case["zones"].as_array().unwrap() { building = zone(&building, footprint, 0.0, number(&case["height"])); }
        let matched = plan::match_zones(&building);
        let after = &matched.building;
        assert_eq!((matched.paired as u64, matched.skipped as u64), (case["paired"].as_u64().unwrap(), case["skipped"].as_u64().unwrap()), "{}", case["name"]);
        assert_eq!(after.faces.len() as u64, case["surfaces"].as_u64().unwrap(), "{}", case["name"]);
        let interzone: f64 = after.faces.iter().filter(|face| matches!(face.boundary, Boundary::Interzone(_))).map(|face| geometry::area(&face.ring)).sum();
        assert!(close(interzone, 2.0 * number(&case["interzoneArea"])), "{}: {interzone}", case["name"]);
        for face in &after.faces {
            if let Boundary::Interzone(partner) = face.boundary {
                assert_eq!(after.face(partner).unwrap().boundary, Boundary::Interzone(face.id));
                assert!(!face.sun && !face.wind);
                assert_eq!(face.class, SurfaceClass::InteriorWall);
            }
            if face.class == SurfaceClass::Floor { assert_eq!(face.boundary, Boundary::Ground); }
        }
        for zone in &after.zones { assert!(close(after.enclosed(zone.id), building.enclosed(zone.id)), "{}: splitting keeps the volume", case["name"]); }
    }
}

fn pointer(x: f64, y: f64, z: f64) -> Pointer {
    Pointer { at: [x, y, z], units_per_pixel: 0.01, free: false }
}

fn drive(state: &State, building: &Building, tool: Tool, selection: &[u32], events: &[(Phase, [f64; 3])]) -> (State, Option<Building>) {
    let mut state = state.clone();
    let mut commit = None;
    for (phase, at) in events {
        let step = session::advance(&state, building, tool, selection, *phase, pointer(at[0], at[1], at[2]), Locale::En);
        state = step.state;
        commit = commit.or(step.commit);
    }
    (state, commit)
}

#[test]
fn clicking_corners_and_the_first_one_again_draws_a_zone() {
    let empty = Building::default();
    let clicks = [[0.0, 0.0, 0.0], [5.0, 0.02, 0.0], [5.0, 4.0, 0.0], [0.03, 4.0, 0.0]];
    let events: Vec<(Phase, [f64; 3])> = clicks.iter().flat_map(|at| [(Phase::Down, *at), (Phase::Up, *at)]).collect();
    let (open, none) = drive(&State::default(), &empty, Tool::DrawZone, &[], &events);
    assert!(none.is_none() && open.points.len() == 12, "nothing is written while the outline is open");
    assert!(!session::preview(&open, &empty, Tool::DrawZone, &[], Locale::En).marks.is_empty());
    let (done, commit) = drive(&open, &empty, Tool::DrawZone, &[], &[(Phase::Down, [0.01, 0.01, 0.0])]);
    let building = commit.expect("the closing click commits");
    assert!(close(building.zones[0].volume, 60.0), "snapping straightens the typed-in corners: {}", building.zones[0].volume);
    assert!(done.points.is_empty());
}

#[test]
fn dragging_draws_a_rectangle_and_escape_leaves_the_building_alone() {
    let empty = Building::default();
    let (open, none) = drive(&State::default(), &empty, Tool::DrawZone, &[], &[(Phase::Down, [0.0, 0.0, 0.0]), (Phase::Move, [4.0, 3.0, 0.0])]);
    assert!(none.is_none());
    assert_eq!(session::preview(&open, &empty, Tool::DrawZone, &[], Locale::En).marks.iter().filter(|mark| matches!(mark, session::Mark::Segment { .. })).count(), 12);
    let cancelled = session::idle(&open, Tool::DrawZone);
    assert!(cancelled.points.is_empty() && !cancelled.held);
    assert!(session::commit(&cancelled, &empty, Locale::En).commit.is_none());
    let (_, commit) = drive(&open, &empty, Tool::DrawZone, &[], &[(Phase::Up, [4.0, 3.0, 0.0])]);
    assert!(close(commit.expect("a swept rectangle commits").zones[0].volume, 36.0));
}

#[test]
fn a_window_drag_needs_a_selected_wall_and_commits_on_release() {
    let building = zone(&Building::default(), &law()["draw"][0]["footprint"], 0.0, 3.0);
    let wall = building.faces[0].id;
    let drag = [(Phase::Down, [1.0, 0.0, 1.0]), (Phase::Move, [3.0, 0.0, 2.0]), (Phase::Up, [3.0, 0.0, 2.0])];
    assert!(drive(&State::default(), &building, Tool::DrawWindow, &[], &drag).1.is_none());
    assert_eq!(session::engagement(&State::default(), &building, Tool::DrawWindow, &[]), session::Engagement::None);
    assert!(matches!(session::engagement(&State::default(), &building, Tool::DrawWindow, &[wall]), session::Engagement::OnSelection { .. }));
    let after = drive(&State::default(), &building, Tool::DrawWindow, &[wall], &drag).1.expect("a window");
    assert!(close(after.apertures[0].area, 2.0) && close(after.apertures[0].sill, 1.0));
}

#[test]
fn a_select_drag_moves_and_a_corner_press_reshapes() {
    let building = zone(&Building::default(), &law()["draw"][0]["footprint"], 0.0, 3.0);
    let zone_id = building.zones[0].id;
    let moved = drive(&State::default(), &building, Tool::Select, &[zone_id], &[(Phase::Down, [2.0, 2.0, 0.0]), (Phase::Up, [4.0, 2.0, 0.0])]).1.expect("a moved zone");
    assert!(moved.faces.iter().all(|face| face.ring.iter().all(|point| point[0] >= 2.0 - 1e-9)));
    let wall = building.faces[0].id;
    let reshaped = drive(&State::default(), &building, Tool::Select, &[wall], &[(Phase::Down, [5.0, 0.0, 0.0]), (Phase::Up, [6.0, -1.0, 0.0])]).1.expect("a dragged corner");
    assert!(reshaped.faces.iter().any(|face| face.ring.iter().any(|point| close(point[0], 6.0) && close(point[1], -1.0))));
    let still = drive(&State::default(), &building, Tool::Select, &[wall], &[(Phase::Down, [2.0, 0.0, 0.0]), (Phase::Up, [2.0, 0.0, 0.0])]);
    assert!(still.1.is_none(), "a click changes nothing");
}

#[test]
fn typed_corners_draw_the_same_zone_as_clicks() {
    let empty = Building::default();
    let mut state = State::default();
    for (x, y, relative) in [(0.0, 0.0, false), (5.0, 0.0, true), (0.0, 4.0, true), (0.0, 4.0, false)] {
        state = session::typed_point(&state, &building, x, y, relative).state;
    }
    state.height = 3.0;
    let building = session::commit(&state, &empty, Locale::En).commit.expect("enter commits");
    assert!(close(building.zones[0].volume, 60.0));
}

/// 👻️ A pointer event that still carries the finished gesture's state meets the building with the new zone and must not reopen the outline.
#[test]
fn a_late_pointer_event_does_not_reopen_a_finished_outline() {
    let empty = Building::default();
    let corners = [[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [4.0, 3.0, 0.0]];
    let events: Vec<(Phase, [f64; 3])> = corners.iter().flat_map(|at| [(Phase::Down, *at), (Phase::Up, *at)]).collect();
    let (open, none) = drive(&State::default(), &empty, Tool::DrawZone, &[], &events);
    assert!(none.is_none() && open.points.len() == 9);
    let drawn = session::commit(&open, &empty, Locale::En).commit.expect("three corners draw a zone");
    let (late, again) = drive(&open, &drawn, Tool::DrawZone, &[], &[(Phase::Move, [9.0, 9.0, 0.0])]);
    assert!(again.is_none() && late.points.is_empty() && !late.held);
}
