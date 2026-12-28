//! 🧪️ The knife against the shared cases: piece areas by the shoelace of the flattened pieces, exact segments where the numbers are closed form.
use super::*;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap()
}

fn read<T: serde::de::DeserializeOwned>(value: &serde_json::Value) -> T {
    serde_json::from_value(value.clone()).unwrap()
}

fn area(ring: &[Point]) -> f64 {
    (0..ring.len()).map(|at| { let (a, b) = (ring[at], ring[(at + 1) % ring.len()]); a[0] * b[1] - b[0] * a[1] }).sum::<f64>() / 2.0
}

fn filled_area(piece: &[PathSegment]) -> f64 {
    contours(piece).unwrap().iter().map(|contour| area(&outline(&edges_of(contour), SAMPLES))).sum::<f64>().abs()
}

fn pieces_of(result: Cut) -> Option<Vec<Vec<PathSegment>>> {
    match result {
        Cut::Pieces(pieces) => Some(pieces),
        Cut::Unchanged => None,
        Cut::NeedsResolving => panic!("needs resolving"),
    }
}

fn close(a: &[PathSegment], b: &[PathSegment]) -> bool {
    let numbers = |list: &[PathSegment]| serde_json::to_value(list).unwrap();
    fn same(a: &serde_json::Value, b: &serde_json::Value) -> bool {
        match (a, b) {
            (serde_json::Value::Number(a), serde_json::Value::Number(b)) => (a.as_f64().unwrap() - b.as_f64().unwrap()).abs() < 1e-6,
            (serde_json::Value::Array(a), serde_json::Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b)),
            (serde_json::Value::Object(a), serde_json::Value::Object(b)) => a.len() == b.len() && a.iter().all(|(key, a)| b.get(key).is_some_and(|b| same(a, b))),
            _ => a == b,
        }
    }
    same(&numbers(a), &numbers(b))
}

#[test]
fn closed_shapes_split_into_the_expected_areas() {
    for row in fixture()["closed"].as_array().unwrap() {
        let segments: Vec<PathSegment> = read(&row["segments"]);
        let result = pieces_of(cut(&segments, &read::<Vec<Point>>(&row["trail"]), row["evenOdd"].as_bool().unwrap()).unwrap());
        let Some(expected) = read::<Option<Vec<f64>>>(&row["areas"]) else {
            assert!(result.is_none(), "{}", row["name"]);
            continue;
        };
        let mut areas: Vec<f64> = result.unwrap().iter().map(|piece| filled_area(piece)).collect();
        areas.sort_by(f64::total_cmp);
        assert_eq!(areas.len(), expected.len(), "{} {areas:?}", row["name"]);
        for (actual, expected) in areas.iter().zip(&expected) {
            assert!((actual - expected).abs() < expected * 2e-4, "{} {areas:?}", row["name"]);
        }
    }
}

#[test]
fn exact_pieces_match_the_shared_cases() {
    for row in fixture()["exact"].as_array().unwrap() {
        let result = pieces_of(cut(&read::<Vec<PathSegment>>(&row["segments"]), &read::<Vec<Point>>(&row["trail"]), true).unwrap());
        let expected: Option<Vec<Vec<PathSegment>>> = read(&row["pieces"]);
        assert_eq!(result.is_some(), expected.is_some(), "{}", row["name"]);
        let (Some(result), Some(expected)) = (result, expected) else { continue };
        assert!(result.len() == expected.len() && result.iter().zip(&expected).all(|(a, b)| close(a, b)), "{} {result:?}", row["name"]);
    }
}

#[test]
fn near_cuts_are_measured_from_the_last_kept_one() {
    for row in fixture()["nearCuts"].as_array().unwrap() {
        let pieces = pieces_of(cut(&read::<Vec<PathSegment>>(&row["segments"]), &read::<Vec<Point>>(&row["trail"]), true).unwrap()).unwrap();
        let ends: Vec<String> = pieces.iter().map(|piece| match piece.last() { Some(PathSegment::Line { to }) => format!("{:.8}", to[0]), other => format!("{other:?}") }).collect();
        assert_eq!(ends, read::<Vec<f64>>(&row["ends"]).iter().map(|end| format!("{end:.8}")).collect::<Vec<_>>(), "{}", row["name"]);
    }
}

#[test]
fn invalid_input_is_refused() {
    for row in fixture()["invalid"].as_array().unwrap() {
        assert!(cut(&read::<Vec<PathSegment>>(&row["segments"]), &read::<Vec<Point>>(&row["trail"]), true).is_err(), "{}", row["name"]);
    }
    assert!(cut(&[PathSegment::Move { to: [f64::NAN, 0.0] }], &[[0.0, 0.0], [1.0, 1.0]], true).is_err());
    assert_eq!(cut(&[], &[[0.0, 0.0], [1.0, 1.0]], true), Ok(Cut::Unchanged));
}

#[test]
fn screen_points_under_a_rotated_zoomed_view_cut_where_drawn() {
    let view = &fixture()["view"];
    let [a, b, c, d, e, f] = crate::inverse(read(&view["matrix"])).unwrap();
    let trail: Vec<Point> = read::<Vec<Point>>(&view["screen"]).iter().map(|&[x, y]| [a * x + c * y + e, b * x + d * y + f]).collect();
    let result = pieces_of(cut(&read::<Vec<PathSegment>>(&view["segments"]), &trail, true).unwrap()).unwrap();
    let expected: Vec<Vec<PathSegment>> = read(&view["pieces"]);
    assert!(result.len() == expected.len() && result.iter().zip(&expected).all(|(a, b)| close(a, b)), "{result:?}");
}

#[test]
fn crossing_and_overlapping_contours_need_resolving() {
    for row in fixture()["resolve"].as_array().unwrap() {
        let result = cut(&read::<Vec<PathSegment>>(&row["segments"]), &read::<Vec<Point>>(&row["trail"]), row["evenOdd"].as_bool().unwrap());
        assert_eq!(result, Ok(Cut::NeedsResolving), "{}", row["name"]);
    }
}

#[test]
fn a_bounded_trail_keeps_its_ends() {
    for row in fixture()["bounded"].as_array().unwrap() {
        assert_eq!(bounded(&read::<Vec<Point>>(&row["points"]), row["limit"].as_u64().unwrap() as usize), read::<Vec<Point>>(&row["expected"]), "{row}");
    }
}

#[test]
fn more_than_the_crossing_capacity_is_refused() {
    let segments: Vec<PathSegment> = (0..600).flat_map(|at| { let x = at as f64 * 3.0; [PathSegment::Move { to: [x, 0.0] }, PathSegment::Line { to: [x, 10.0] }, PathSegment::Move { to: [x + 1.0, 0.0] }, PathSegment::Line { to: [x + 1.0, 10.0] }] }).collect();
    assert_eq!(cut(&segments, &[[-1.0, 5.0], [2000.0, 5.0]], true), Err("drawing.knife.capacity"));
}

#[test]
fn turns_of_any_size_give_the_same_answer_and_stay_bounded() {
    let fixture = fixture();
    for row in fixture["closed"].as_array().unwrap().iter().chain(fixture["resolve"].as_array().unwrap()) {
        let (segments, trail, even_odd): (Vec<PathSegment>, Vec<Point>, bool) = (read(&row["segments"]), read(&row["trail"]), row["evenOdd"].as_bool().unwrap());
        for budget in [1, 7, KNIFE_TURN] {
            let mut job = CutJob::new(&segments, &trail, even_odd).unwrap();
            let mut before = job.progress();
            while !job.advance(budget).unwrap() {
                assert!(job.last_turn_cost() < budget + KNIFE_UNIT_CEILING, "{}", row["name"]);
                assert!(job.progress().0 >= before.0 && job.progress().1 == before.1, "{}", row["name"]);
                before = job.progress();
            }
            assert_eq!(job.finish(), Some(cut(&segments, &trail, even_odd).unwrap()), "{} {budget}", row["name"]);
            assert_eq!(job.finish(), None, "{}", row["name"]);
        }
    }
}
