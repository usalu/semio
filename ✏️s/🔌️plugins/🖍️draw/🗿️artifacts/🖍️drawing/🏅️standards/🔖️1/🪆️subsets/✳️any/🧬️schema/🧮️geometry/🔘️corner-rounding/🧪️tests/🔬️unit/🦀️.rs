//! 🧪️ Live corners against the shared cases; the expected areas and points are closed forms.
use super::*;
use serde_json::Value;

fn fixture() -> Value { serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap() }
fn corners(value: &Value) -> Vec<Corner> { value.as_array().unwrap().iter().map(|row| Corner { index: row[0].as_u64().unwrap() as usize, radius: row[1].as_f64().unwrap() }).collect() }
fn path(fixture: &Value, row: &Value) -> Vec<PathSegment> { serde_json::from_value(fixture["paths"][row["path"].as_str().unwrap()].clone()).unwrap() }

fn same(own: &[Corner], expected: &[Corner], row: &Value) {
    assert_eq!(own.len(), expected.len(), "{row}: {own:?}");
    for (a, b) in own.iter().zip(expected) { assert!(a.index == b.index && (a.radius - b.radius).abs() < 1e-6, "{row}: {own:?}"); }
}

fn area(segments: &[PathSegment]) -> f64 {
    let (mut pen, mut start, mut twice) = ([0.0; 2], [0.0; 2], 0.0_f64);
    let mut add = |a: [f64; 2], b: [f64; 2]| twice += a[0] * b[1] - b[0] * a[1];
    for segment in segments {
        match segment {
            PathSegment::Move { to } => { pen = *to; start = *to; }
            PathSegment::Line { to } => { add(pen, *to); pen = *to; }
            PathSegment::Cubic { ctrl1, ctrl2, to } => {
                let curve = [pen, *ctrl1, *ctrl2, *to];
                for step in 1..=2000 { let next = point(&curve, f64::from(step) / 2000.0); add(pen, next); pen = next; }
            }
            PathSegment::Close => { add(pen, start); pen = start; }
            other => panic!("{other:?}"),
        }
    }
    (twice / 2.0).abs()
}

#[test]
fn outlines_match_the_shared_cases() {
    let fixture = fixture();
    for row in fixture["outlines"].as_array().unwrap() {
        let result = round_corners(&path(&fixture, row), &corners(&row["corners"]));
        same(&result.applied, &corners(&row["applied"]), row);
        let kinds: String = result.segments.iter().map(|segment| match segment { PathSegment::Move { .. } => 'M', PathSegment::Line { .. } => 'L', PathSegment::Cubic { .. } => 'C', PathSegment::Close => 'Z', _ => '?' }).collect();
        assert_eq!(kinds, row["kinds"].as_str().unwrap(), "{row}");
        let anchors: Vec<[f64; 2]> = result.segments.iter().filter_map(end).collect();
        assert_eq!(anchors.len(), row["anchors"].as_array().unwrap().len(), "{row}");
        for (own, expected) in anchors.iter().zip(row["anchors"].as_array().unwrap()) {
            assert!(span(*own, [expected[0].as_f64().unwrap(), expected[1].as_f64().unwrap()]) < 0.01, "{row}: {anchors:?}");
        }
        if let Some(expected) = row["area"].as_f64() { assert!((area(&result.segments) - expected).abs() < 1e-4, "{row}: {}", area(&result.segments)); }
    }
}

#[test]
fn a_job_fits_one_corner_per_turn_and_answers_the_same() {
    let fixture = fixture();
    for row in fixture["outlines"].as_array().unwrap() {
        let (segments, list) = (path(&fixture, row), corners(&row["corners"]));
        let mut job = RoundingJob::new(&segments, &list);
        let mut turns = 0;
        while !job.advance(1) { turns += 1; assert_eq!(job.progress().0, turns, "{row}"); }
        assert_eq!(job.progress().0, job.progress().1, "{row}");
        assert_eq!(job.finish(), round_corners(&segments, &list), "{row}");
    }
    let row = &fixture["outlines"][1];
    let mut job = RoundingJob::new(&path(&fixture, row), &corners(&row["corners"]));
    let mut samples = 0;
    while !job.sample(1) { samples += 1; }
    assert_eq!((samples, job.progress()), (3, (0, 8)));
    assert!(!job.advance(1));
    assert_eq!(job.progress(), (1, 8));
}

#[test]
fn a_rounded_square_loses_four_minus_pi_radius_squared() {
    let fixture = fixture();
    let row = &fixture["outlines"][1];
    let lost = 100.0 - area(&round_corners(&path(&fixture, row), &corners(&row["corners"])).segments);
    assert!((lost - (4.0 - std::f64::consts::PI) * 4.0).abs() < 0.01, "{lost}");
}

#[test]
fn a_closed_contour_with_every_corner_rounded_has_no_kink() {
    let fixture = fixture();
    for row in fixture["smooth"].as_array().unwrap() {
        let result = round_corners(&path(&fixture, row), &corners(&row["corners"]));
        assert_eq!(result.applied.len(), 2, "{row}");
        let mut pen = [0.0; 2];
        let mut ends = Vec::new();
        for segment in &result.segments {
            match segment {
                PathSegment::Move { to } => pen = *to,
                PathSegment::Cubic { ctrl1, ctrl2, to } => { ends.push(([ctrl1[0] - pen[0], ctrl1[1] - pen[1]], [to[0] - ctrl2[0], to[1] - ctrl2[1]])); pen = *to; }
                PathSegment::Close => {}
                other => panic!("{other:?}"),
            }
        }
        for (index, (_, into)) in ends.iter().enumerate() {
            let out = ends[(index + 1) % ends.len()].0;
            assert!((into[0] * out[1] - into[1] * out[0]).atan2(into[0] * out[0] + into[1] * out[1]).abs() < 0.02, "{row}: {index}");
        }
    }
}

#[test]
fn validation_matches_the_shared_cases() {
    for row in fixture()["validation"].as_array().unwrap() {
        assert_eq!(validate_corners(row["segments"].as_u64().unwrap() as usize, &corners(&row["corners"])).is_ok(), row["valid"].as_bool().unwrap(), "{row}");
    }
    assert!(validate_corners(2, &[Corner { index: 0, radius: f64::NAN }]).is_err());
}

#[test]
fn an_assembled_path_adopts_the_radii_of_its_parts() {
    let fixture = fixture();
    for row in fixture["adopt"].as_array().unwrap() {
        let sources: Vec<(Vec<PathSegment>, Vec<Corner>, [f64; 6])> = row["sources"].as_array().unwrap().iter().map(|source| (path(&fixture, source), corners(&source["corners"]), serde_json::from_value(source["matrix"].clone()).unwrap_or([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]))).collect();
        let borrowed: Vec<(&[PathSegment], &[Corner], [f64; 6])> = sources.iter().map(|(segments, list, matrix)| (segments.as_slice(), list.as_slice(), *matrix)).collect();
        let piece: Vec<PathSegment> = serde_json::from_value(row["piece"].clone()).unwrap();
        same(&adopt_corners(&borrowed, &piece), &corners(&row["expected"]), row);
    }
}

#[test]
fn radii_follow_path_edits() {
    let fixture = fixture();
    for row in fixture["remap"].as_array().unwrap() {
        let edit: PathEdit = serde_json::from_value(row["edit"].clone()).unwrap();
        same(&remap(&path(&fixture, row), &corners(&row["corners"]), &edit).unwrap(), &corners(&row["expected"]), row);
    }
}
