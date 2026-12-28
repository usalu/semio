//! 🧪️ Hobby splines against the shared cases; the angles are solved a second time by a plain dense elimination over the
//! unreduced system, and circles are sampled against the exact bound `√(1 + (1−cos π/n)³ / (27 (1+cos π/n))) − 1`.
use super::*;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap()
}

fn points(value: &Value) -> Vec<CurvaturePoint> {
    value.as_array().unwrap().iter().map(|row| CurvaturePoint { point: serde_json::from_value(row["point"].clone()).unwrap(), corner: row["corner"].as_bool().unwrap() }).collect()
}

fn values(segment: &PathSegment) -> (&'static str, Vec<f64>) {
    match segment {
        PathSegment::Move { to } => ("move", to.to_vec()),
        PathSegment::Line { to } => ("line", to.to_vec()),
        PathSegment::Cubic { ctrl1, ctrl2, to } => ("cubic", [*ctrl1, *ctrl2, *to].concat()),
        PathSegment::Close => ("close", Vec::new()),
        _ => ("other", Vec::new()),
    }
}

fn near(a: [f64; 2], b: [f64; 2]) -> bool {
    distance(a, b) < 1e-8
}

fn controls(segment: &PathSegment, from: [f64; 2]) -> [[f64; 2]; 2] {
    match *segment {
        PathSegment::Cubic { ctrl1, ctrl2, .. } => [ctrl1, ctrl2],
        PathSegment::Line { to } => [1.0, 2.0].map(|third| [from[0] + (to[0] - from[0]) * third / 3.0, from[1] + (to[1] - from[1]) * third / 3.0]),
        _ => panic!("a drawn segment"),
    }
}

fn end(segment: &PathSegment) -> [f64; 2] {
    match *segment {
        PathSegment::Move { to } | PathSegment::Line { to } | PathSegment::Cubic { to, .. } => to,
        _ => panic!("a segment with an end"),
    }
}

fn gauss(mut rows: Vec<Vec<f64>>) -> Vec<f64> {
    let size = rows.len();
    for column in 0..size {
        let pivot = (column..size).max_by(|a, b| rows[*a][column].abs().total_cmp(&rows[*b][column].abs())).unwrap();
        rows.swap(column, pivot);
        for row in 0..size {
            if row != column {
                let factor = rows[row][column] / rows[column][column];
                for at in column..=size {
                    rows[row][at] -= factor * rows[column][at];
                }
            }
        }
    }
    (0..size).map(|at| rows[at][size] / rows[at][at]).collect()
}

fn dense(run: &[[f64; 2]], cyclic: bool) -> Vec<[f64; 2]> {
    let count = run.len();
    let chords = if cyclic { count } else { count - 1 };
    let chord = |at: usize| difference(run[(at + 1) % count], run[at]);
    let length = |at: usize| chord(at)[0].hypot(chord(at)[1]);
    let mut rows = Vec::new();
    let mut row = |entries: &[(usize, f64)], value: f64| {
        let mut line = vec![0.0; 2 * chords + 1];
        for &(column, entry) in entries {
            line[column] += entry;
        }
        line[2 * chords] = value;
        rows.push(line);
    };
    for at in usize::from(!cyclic)..chords {
        let before = (at + chords - 1) % chords;
        let (a, b) = (chord(before), chord(at));
        let psi = (a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1]);
        row(&[(2 * at, 1.0), (2 * before + 1, 1.0)], -psi);
        row(&[(2 * before, 2.0 / length(before)), (2 * before + 1, -4.0 / length(before)), (2 * at + 1, -2.0 / length(at)), (2 * at, 4.0 / length(at))], 0.0);
    }
    if !cyclic {
        row(&[(0, 1.0), (1, -1.0)], 0.0);
        row(&[(2 * chords - 1, 1.0), (2 * chords - 2, -1.0)], 0.0);
    }
    let solution = gauss(rows);
    (0..chords).map(|at| [solution[2 * at], solution[2 * at + 1]]).collect()
}

fn assert_segments(actual: &[PathSegment], row: &Value) {
    let expected: Vec<PathSegment> = serde_json::from_value(row["segments"].clone()).unwrap();
    assert_eq!(actual.len(), expected.len(), "{}", row["name"]);
    for (actual, expected) in actual.iter().zip(&expected) {
        let (kind, numbers) = values(actual);
        let (wanted, goals) = values(expected);
        assert_eq!(kind, wanted, "{}", row["name"]);
        assert!(numbers.iter().zip(&goals).all(|(a, b)| (a - b).abs() < 1e-9), "{}: {numbers:?} {goals:?}", row["name"]);
    }
}

#[test]
fn shared_cases() {
    for row in fixture()["cases"].as_array().unwrap() {
        assert_segments(&curvature_path(&points(&row["points"]), row["closed"].as_bool().unwrap()), row);
    }
}

#[test]
fn screen_points_go_through_the_whole_inverse_view_matrix() {
    for row in fixture()["views"].as_array().unwrap() {
        let view: [f64; 6] = serde_json::from_value(row["view"].clone()).unwrap();
        let back = crate::inverse(view).unwrap();
        let document = |value: &Value| {
            let [x, y]: [f64; 2] = serde_json::from_value(value.clone()).unwrap();
            [back[0] * x + back[2] * y + back[4], back[1] * x + back[3] * y + back[5]]
        };
        let points: Vec<CurvaturePoint> = row["screen"].as_array().unwrap().iter().map(|point| CurvaturePoint { point: document(point), corner: false }).collect();
        assert_segments(&curvature_path(&points, false), row);
        let tolerance = row["pickPixels"].as_f64().unwrap() / view[0].hypot(view[1]);
        for pick in row["picks"].as_array().unwrap() {
            assert_eq!(curvature_hit(&points, document(&pick["screen"]), tolerance), pick["index"].as_u64().map(|at| at as usize), "{}", row["name"]);
        }
    }
}

#[test]
fn passes_through_every_point_turns_smoothly_and_solves_the_dense_system() {
    for row in fixture()["shapes"].as_array().unwrap() {
        let (points, closed) = (points(&row["points"]), row["closed"].as_bool().unwrap());
        let count = points.len();
        let chords = if closed { count } else { count - 1 };
        let segments = curvature_path(&points, closed);
        assert_eq!(segments.len(), 1 + chords + usize::from(closed));
        for at in 0..chords {
            assert_eq!(end(&segments[at + 1]), points[(at + 1) % count].point);
        }
        for at in 0..count {
            if points[at].corner || !closed && (at == 0 || at == count - 1) {
                continue;
            }
            let before = (at + chords - 1) % chords;
            let incoming = difference(points[at].point, controls(&segments[before + 1], points[before].point)[1]);
            let outgoing = difference(controls(&segments[at + 1], points[at].point)[0], points[at].point);
            let scale = incoming[0].hypot(incoming[1]) * outgoing[0].hypot(outgoing[1]);
            assert!(((incoming[0] * outgoing[1] - incoming[1] * outgoing[0]) / scale).abs() < 1e-9, "{}", row["name"]);
            assert!((incoming[0] * outgoing[0] + incoming[1] * outgoing[1]) / scale > 1.0 - 1e-9, "{}", row["name"]);
        }
        let breaks: Vec<usize> = (0..count).filter(|&at| points[at].corner || !closed && (at == 0 || at == count - 1)).collect();
        let runs: Vec<(Vec<usize>, bool)> = if breaks.is_empty() {
            vec![((0..count).collect(), true)]
        } else {
            (0..if closed { breaks.len() } else { breaks.len() - 1 })
                .map(|at| {
                    let (start, stop) = (breaks[at], breaks[(at + 1) % breaks.len()]);
                    ((0..=(stop + count - start - 1) % count + 1).map(|step| (start + step) % count).collect(), false)
                })
                .collect()
        };
        for (run, cyclic) in runs {
            let corners: Vec<[f64; 2]> = run.iter().map(|&at| points[at].point).collect();
            if !cyclic && corners.len() == 2 {
                continue;
            }
            for (step, [theta, phi]) in dense(&corners, cyclic).into_iter().enumerate() {
                let (from, to) = (corners[step], corners[(step + 1) % corners.len()]);
                let (out, back) = (turned(difference(to, from), theta), turned(difference(to, from), -phi));
                let (first, second) = (velocity(theta, phi), velocity(phi, theta));
                let [a, b] = controls(&segments[run[step] + 1], from);
                assert!(near(a, [from[0] + out[0] * first, from[1] + out[1] * first]), "{}", row["name"]);
                assert!(near(b, [to[0] - back[0] * second, to[1] - back[1] * second]), "{}", row["name"]);
            }
        }
    }
}

#[test]
fn circles_stay_within_the_exact_bound() {
    for count in fixture()["circles"].as_array().unwrap() {
        let count = count.as_u64().unwrap() as usize;
        let radius = 100.0;
        let points: Vec<CurvaturePoint> = (0..count).map(|at| {
            let (sin, cos) = (2.0 * PI * at as f64 / count as f64).sin_cos();
            CurvaturePoint { point: [radius * cos, radius * sin], corner: false }
        }).collect();
        let cosine = (PI / count as f64).cos();
        let bound = radius * (1.0 + (1.0 - cosine).powi(3) / (27.0 * (1.0 + cosine))).sqrt();
        let segments = curvature_path(&points, true);
        let mut worst = 0.0_f64;
        for at in 0..count {
            let PathSegment::Cubic { ctrl1, ctrl2, to } = segments[at + 1] else { panic!("a cubic") };
            let samples = (0..=32).map(|step| f64::from(step) / 32.0).chain([0.5 - 3.0_f64.sqrt() / 6.0, 0.5 + 3.0_f64.sqrt() / 6.0]);
            for t in samples {
                let u = 1.0 - t;
                let [x, y] = [0, 1].map(|axis| u * u * u * points[at].point[axis] + 3.0 * u * u * t * ctrl1[axis] + 3.0 * u * t * t * ctrl2[axis] + t * t * t * to[axis]);
                let reached = x.hypot(y);
                assert!(reached >= radius - 1e-9 && reached <= bound + 1e-9);
                worst = worst.max(reached);
            }
        }
        assert!((worst - bound).abs() < 1e-9);
    }
}

#[test]
fn the_pointer_extends_the_draft() {
    for row in fixture()["previews"].as_array().unwrap() {
        let pointer: Option<[f64; 2]> = serde_json::from_value(row["pointer"].clone()).unwrap();
        let draft = curvature_preview(&points(&row["points"]), pointer, row["closed"].as_bool().unwrap());
        assert_eq!(draft.pointer, row["segment"].as_u64().map(|at| at as usize), "{}", row["name"]);
        if let Some(at) = draft.pointer {
            assert_eq!(Some(end(&draft.segments[at])), pointer);
        }
    }
}

#[test]
fn bounded_finite_and_hit_testable() {
    let many: Vec<CurvaturePoint> = (0..400).map(|at| CurvaturePoint { point: [f64::from(at), f64::from(at % 7) * 3.0], corner: false }).collect();
    assert_eq!(curvature_path(&many, false).len(), CURVATURE_CAPACITY);
    assert!(curvature_path(&[CurvaturePoint { point: [f64::NAN, 0.0], corner: false }], false).is_empty());
    assert_eq!(curvature_hit(&many, [10.0, 9.0], 1.0), Some(10));
    assert_eq!(curvature_hit(&many, [-50.0, 0.0], 1.0), None);
}
