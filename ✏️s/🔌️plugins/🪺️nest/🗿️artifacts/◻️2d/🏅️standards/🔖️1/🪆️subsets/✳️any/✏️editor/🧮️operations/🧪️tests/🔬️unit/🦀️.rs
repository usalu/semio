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
    let mutations = drop_at(&document, &["a#0".into()], [1.0, 1.0], [61.0, 31.0], true, false);
    assert_eq!(mutations.len(), 1, "one history entry");
    let next = applied(&document, &mutations);
    let moved = next.placements.iter().find(|placement| placement.key().to_string() == "a#0").unwrap();
    assert_eq!((moved.pose.x, moved.pose.y, moved.pinned), (60.0, 30.0, true));
}

#[test]
fn filling_places_only_the_missing_copies() {
    let document = document();
    let next = applied(&document, &fill_remaining(&document).expect("fits"));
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
    assert!(turn(&document, &["a#0".into()], 0.0, true).is_empty());
    let mutations = turn(&document, &["a#1".into()], 90.0, true);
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
    let next = applied(&document, &place_part(&document, part, at, true, false));
    let found = next.placements.iter().find(|placement| placement.key().to_string() == drop["key"].as_str().unwrap()).expect("placed");
    for (actual, expected) in [found.pose.x, found.pose.y, found.pose.angle].into_iter().zip(drop["pose"].as_array().unwrap()) {
        assert!((actual - expected.as_f64().unwrap()).abs() < 1e-9, "{:?}", found.pose);
    }
    assert!(found.pinned);
    assert!(place_part(&next, part, at, true, false).is_empty(), "no copy is left");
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
