//! 🧪️ The plan against the shared cases, answered by a unit-cell kernel: every cell of an answer is its own square ring.
use super::*;
use crate::face_picking::holds;
use std::collections::BTreeSet;

fn cells(rings: &Rings) -> BTreeSet<(i64, i64)> {
    (-2..10).flat_map(|x| (-2..10).map(move |y| (x, y))).filter(|&(x, y)| holds(rings, [x as f64 + 0.5, y as f64 + 0.5])).collect()
}

fn answer(request: Request<'_>) -> Rings {
    let (a, b) = (cells(request.first), cells(request.second));
    let out: BTreeSet<(i64, i64)> = match request.operation {
        Operation::Intersect => a.intersection(&b).copied().collect(),
        Operation::Subtract => a.difference(&b).copied().collect(),
        Operation::Unite => a.union(&b).copied().collect(),
    };
    out.into_iter().map(|(x, y)| { let (x, y) = (x as f64, y as f64); vec![[x, y], [x + 1.0, y], [x + 1.0, y + 1.0], [x, y + 1.0]] }).collect()
}

fn run(mut plan: Plan) -> Plan {
    let mut before = plan.progress();
    loop {
        let Some(region) = plan.request().map(answer) else { return plan };
        plan.accept(region);
        let now = plan.progress();
        assert!(now.0 >= before.0 && now.0 <= now.1 && now.1 == before.1, "{before:?} {now:?}");
        before = now;
    }
}

fn rect(side: [f64; 4]) -> Rings {
    let [l, t, r, b] = side;
    vec![vec![[l, t], [r, t], [r, b], [l, b]]]
}

#[test]
fn every_mode_matches_the_shared_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let shapes: Vec<Rings> = case["rects"].as_array().unwrap().iter().map(|row| rect(std::array::from_fn(|at| row[at].as_f64().unwrap()))).collect();
        let keys: Vec<Option<String>> = case["keys"].as_array().unwrap().iter().map(|key| key.as_str().map(str::to_string)).collect();
        for (mode, name) in [(Mode::Divide, "divide"), (Mode::Trim, "trim"), (Mode::Merge, "merge"), (Mode::Crop, "crop")] {
            let plan = run(Plan::new(mode, shapes.clone(), keys.clone(), FACE_CAPACITY));
            let mut rows: Vec<(Vec<usize>, i64)> = plan.faces().unwrap().iter().map(|face| (face.members.clone(), face.region.iter().map(|ring| area(ring).abs()).sum::<f64>().round() as i64)).collect();
            let mut expected: Vec<(Vec<usize>, i64)> = case[name].as_array().unwrap().iter().map(|face| (face["members"].as_array().unwrap().iter().map(|id| id.as_u64().unwrap() as usize).collect(), face["area"].as_i64().unwrap())).collect();
            rows.sort();
            expected.sort();
            assert_eq!(rows, expected, "{name} {case}");
        }
    }
}

#[test]
fn non_finite_points_are_dropped() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let number = |value: &serde_json::Value| value.as_f64().unwrap_or_else(|| value.as_str().unwrap().parse().unwrap());
    for case in fixture["nonFinite"].as_array().unwrap() {
        let shapes: Vec<Rings> = case["shapes"].as_array().unwrap().iter().map(|shape| shape.as_array().unwrap().iter().map(|ring| ring.as_array().unwrap().iter().map(|point| [number(&point[0]), number(&point[1])]).collect()).collect()).collect();
        let plan = run(Plan::new(Mode::Divide, shapes, Vec::new(), FACE_CAPACITY));
        let mut rows: Vec<(Vec<usize>, i64)> = plan.faces().unwrap().iter().map(|face| (face.members.clone(), face.region.iter().map(|ring| area(ring).abs()).sum::<f64>().round() as i64)).collect();
        let mut expected: Vec<(Vec<usize>, i64)> = case["divide"].as_array().unwrap().iter().map(|face| (face["members"].as_array().unwrap().iter().map(|id| id.as_u64().unwrap() as usize).collect(), face["area"].as_i64().unwrap())).collect();
        rows.sort();
        expected.sort();
        assert_eq!(rows, expected, "{}", case["name"]);
    }
}

#[test]
fn refuses_more_faces_than_the_capacity() {
    let plan = run(Plan::new(Mode::Divide, vec![rect([0.0, 0.0, 4.0, 4.0]), rect([2.0, 2.0, 6.0, 6.0])], Vec::new(), 2));
    assert!(plan.full() && plan.faces().is_none());
}

#[test]
fn empty_and_non_finite_input_needs_no_boolean() {
    for shapes in [Vec::new(), vec![Vec::new()], vec![rect([0.0, 0.0, f64::NAN, 1.0])]] {
        let mut plan = Plan::new(Mode::Merge, shapes, Vec::new(), FACE_CAPACITY);
        assert!(plan.request().is_none());
        assert_eq!(plan.faces(), Some(&[][..]));
    }
}
