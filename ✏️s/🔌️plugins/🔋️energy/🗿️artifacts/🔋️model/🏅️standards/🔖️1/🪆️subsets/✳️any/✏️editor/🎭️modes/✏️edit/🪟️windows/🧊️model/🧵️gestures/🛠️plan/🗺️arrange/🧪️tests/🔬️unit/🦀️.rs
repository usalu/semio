//! 🧪️ Arranged buildings agree with the neutral fixture written by an independent script.

use super::*;
use super::super::draw_zone;
use super::super::window_at;
use serde_json::Value;

fn law() -> Value {
    serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).expect("the arrange fixture is json")
}

fn number(value: &Value) -> f64 {
    value.as_f64().expect("a number")
}

fn plan_point(value: &Value) -> P2 {
    [number(&value[0]), number(&value[1])]
}

fn arrangement(value: &Value) -> Arrangement {
    let offset = || [number(&value["offset"][0]), number(&value["offset"][1]), number(&value["offset"][2])];
    let count = || number(&value["count"]) as u32;
    let in_place = || value["inPlace"].as_bool().expect("a flag");
    match value["kind"].as_str().expect("a kind") {
        "copy" => Arrangement::Copy { offset: offset() },
        "array" => Arrangement::Array { count: count(), offset: offset() },
        "mirror" => Arrangement::Mirror { from: plan_point(&value["from"]), to: plan_point(&value["to"]), in_place: in_place() },
        "rotate" => Arrangement::Rotate { degrees: number(&value["degrees"]), pivot: (!value["pivot"].is_null()).then(|| plan_point(&value["pivot"])), in_place: in_place() },
        "storeys" => Arrangement::Storeys { count: count(), height: number(&value["height"]) },
        other => panic!("unknown kind {other}"),
    }
}

fn base(law: &Value) -> Building {
    let base = &law["base"];
    let footprint: Vec<P2> = base["footprint"].as_array().unwrap().iter().map(plan_point).collect();
    let zone = draw_zone(&Building::default(), &footprint, 0.0, number(&base["height"]), None, Locale::En).expect("a zone");
    let window = &base["window"];
    window_at(&zone, zone.faces[0].id, number(&window["width"]), number(&window["height"]), number(&window["sill"]), Some(number(&window["offset"])), Locale::En).expect("a window")
}

fn key(ring: &[P3]) -> Vec<[i64; 3]> {
    let mut key: Vec<[i64; 3]> = ring.iter().map(|point| point.map(|value| (value * 1000.0).round() as i64)).collect();
    key.sort_unstable();
    key
}

fn expected_key(ring: &Value) -> Vec<[i64; 3]> {
    ring.as_array().unwrap().iter().map(|point| [0, 1, 2].map(|axis| (number(&point[axis]) * 1000.0).round() as i64)).collect()
}

#[test]
fn arrangements_reach_the_expected_buildings() {
    let law = law();
    let before = base(&law);
    for case in law["cases"].as_array().unwrap() {
        let name = &case["name"];
        let expected = &case["expected"];
        let sources: Vec<u32> = before.zones.iter().map(|zone| zone.id).collect();
        let after = arrange(&before, &arrangement(&case["arrangement"]), &sources).unwrap_or_else(|refusal| panic!("{name}: {refusal:?}")).building;
        assert_eq!(after.zones.len() as u64, expected["zones"].as_u64().unwrap(), "{name}");
        assert_eq!(after.pairs.len() as u64, expected["pairs"].as_u64().unwrap(), "{name}");
        let area = |wanted: fn(Boundary) -> bool| after.faces.iter().filter(|face| wanted(face.boundary)).map(|face| geometry::area(&face.ring)).sum::<f64>();
        for (label, found) in [("interzone", area(|boundary| matches!(boundary, Boundary::Interzone(_)))), ("ground", area(|boundary| boundary == Boundary::Ground)), ("outdoor", area(|boundary| boundary == Boundary::Outdoor))] {
            assert!((found - number(&expected["areasM2"][label])).abs() < 1e-6, "{name}: {label} {found}");
        }
        let corners: std::collections::BTreeSet<[i64; 3]> = after.faces.iter().flat_map(|face| key(&face.ring)).collect();
        assert_eq!(corners.into_iter().collect::<Vec<_>>(), expected_key(&expected["corners"]), "{name}");
        let mut windows: Vec<Vec<[i64; 3]>> = after.apertures.iter().map(|window| key(&window.ring)).collect();
        windows.sort();
        assert_eq!(windows, expected["windows"].as_array().unwrap().iter().map(expected_key).collect::<Vec<_>>(), "{name}");
        for zone in &after.zones {
            assert!((after.enclosed(zone.id) - zone.volume).abs() < 1e-6, "{name}: {} stays closed and outward", zone.name);
        }
    }
}

#[test]
fn impossible_arrangements_are_refused_in_both_languages() {
    let law = law();
    let before = base(&law);
    let sources = [before.zones[0].id];
    for case in law["refusals"].as_array().unwrap() {
        let refusal = arrange(&before, &arrangement(&case["arrangement"]), &sources).expect_err("refused");
        assert_eq!(refusal.code(), case["code"].as_str().unwrap(), "{}", case["name"]);
        assert_ne!(refusal.message(Locale::En), refusal.message(Locale::De));
    }
    assert_eq!(arrange(&before, &Arrangement::Copy { offset: [9.0, 0.0, 0.0] }, &[]).expect_err("nothing selected"), ArrangeRefusal::NoZone);
}
