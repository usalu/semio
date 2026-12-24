//! 🧲️ Object snaps against the shared fixture its python oracle recomputes, and the cost of a pointer move.

use super::*;
use semio_framework_value::DslValue;

const FIXTURE: &str = include_str!("../../../../../../../../../🎬️interaction-spec/🧪️tests/🧫️fixtures/🧲️object-snaps/🔣️.json");
const CHORDS_PER_TURN: f64 = 64.0;

fn number(value: &DslValue) -> f64 {
    value.as_f64().expect("number")
}

fn point(value: &DslValue) -> Point {
    let sides = value.as_array().expect("point");
    std::array::from_fn(|axis| number(&sides[axis]))
}

fn line(index: &mut SceneIndex, from: Point, to: Point) {
    let owner = u32::try_from(index.ids.len() - 1).expect("owner");
    index.feature(SnapKind::Endpoint, from, owner);
    index.feature(SnapKind::Endpoint, to, owner);
    index.feature(SnapKind::Midpoint, middle(from, to), owner);
    index.edge(from, to, owner, Shape::Straight);
}

fn arc(index: &mut SceneIndex, center: Point, radius: f64, start: f64, sweep: f64) {
    let owner = u32::try_from(index.ids.len() - 1).expect("owner");
    let from = [center[0] + radius * start.cos(), center[1] + radius * start.sin(), center[2]];
    let arc = Arc3::new(center, [0.0, 0.0, 1.0], from, sweep).expect("arc");
    let shape = index.arc(arc, owner);
    index.feature(SnapKind::Endpoint, arc.at(0.0), owner);
    index.feature(SnapKind::Endpoint, arc.at(sweep), owner);
    index.feature(SnapKind::Midpoint, arc.at(sweep / 2.0), owner);
    index.feature(SnapKind::Center, center, owner);
    let steps = (sweep / TAU * CHORDS_PER_TURN).ceil() as u32;
    for step in 0..steps {
        let at = |step: u32| arc.at(sweep * f64::from(step) / f64::from(steps));
        index.edge(at(step), at(step + 1), owner, shape);
    }
}

#[test]
fn object_snaps_agree_with_the_fixture() {
    let fixture: DslValue = semio_framework_pack_json::from_json_str(FIXTURE, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture");
    let mut index = SceneIndex::default();
    for object in fixture.get("objects").and_then(DslValue::as_array).expect("objects") {
        index.ids.push(object.get("id").and_then(DslValue::as_str).expect("id").to_string());
        if let Some(ends) = object.get("line").and_then(DslValue::as_array) {
            line(&mut index, point(&ends[0]), point(&ends[1]));
        } else {
            let row = object.get("arc").expect("arc");
            let angle = |key: &str| number(row.get(key).expect("angle")).to_radians();
            arc(&mut index, point(row.get("center").expect("center")), number(row.get("radius").expect("radius")), angle("start"), angle("sweep"));
        }
    }
    let reach = number(fixture.get("reach").expect("reach"));
    let tolerance = number(fixture.get("tolerance").expect("tolerance"));
    for case in fixture.get("cases").and_then(DslValue::as_array).expect("cases") {
        let name = case.get("name").and_then(DslValue::as_str).expect("name");
        let off = SnapOff::from_names(case.get("off").and_then(DslValue::as_array).into_iter().flatten().filter_map(DslValue::as_str));
        let got = index.snap_from(point(case.get("point").expect("point")), reach, case.get("from").map(point), off);
        let want = case.get("expect").expect("expect");
        for key in ["kind", "id"] {
            assert_eq!(got.get(key).and_then(DslValue::as_str), want.get(key).and_then(DslValue::as_str), "{name}: {key} of {got:?}");
        }
        let (got, want) = (point(got.get("point").expect("point")), point(want.get("point").expect("point")));
        assert!(distance(got, want) <= tolerance, "{name}: {got:?} is not {want:?}");
    }
}

#[test]
fn a_pointer_move_among_ten_thousand_objects_examines_only_its_neighbourhood() {
    let probes = [100u32, 10_000].map(|count| {
        let mut index = SceneIndex::default();
        for object in 0..count {
            index.ids.push(format!("o{object}"));
            let (x, y) = (f64::from(object % 100) * 5.0, f64::from(object / 100) * 5.0);
            line(&mut index, [x, y, 0.0], [x + 3.0, y, 0.0]);
            arc(&mut index, [x + 1.5, y + 1.5, 0.0], 1.0, 0.0, TAU);
        }
        for step in 0..100 {
            index.snap_from([1.0 + f64::from(step) * 0.01, 0.1, 0.0], DEFAULT_TOLERANCE, Some([1.0, 3.0, 0.0]), SnapOff::default());
        }
        index.probes()
    });
    assert!(probes[0] > 0 && probes[1] <= probes[0] + probes[0] / 4, "probes grew with the scene: {probes:?}");
}
