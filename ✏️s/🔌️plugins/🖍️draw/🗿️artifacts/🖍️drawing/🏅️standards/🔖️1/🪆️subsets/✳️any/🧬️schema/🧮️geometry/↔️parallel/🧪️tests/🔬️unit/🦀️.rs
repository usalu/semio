//! 🧪️ One-sided offsets against the shared cases; straight pieces and circle radii are closed forms.
use super::*;
use serde_json::Value;

fn fixture() -> Value { serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap() }
fn path(fixture: &Value, row: &Value) -> Vec<PathSegment> { serde_json::from_value(fixture["paths"][row["path"].as_str().unwrap()].clone()).unwrap() }
fn run(fixture: &Value, row: &Value) -> Vec<Vec<[f64; 2]>> {
    let join = StrokeJoin::parse(row["join"].as_str().unwrap_or("miter")).unwrap();
    let mut pieces: Vec<Vec<[f64; 2]>> = Vec::new();
    for segment in parallel(&path(fixture, row), row["distance"].as_f64().unwrap(), join, 0.01).unwrap() {
        match segment {
            PathSegment::Move { to } => pieces.push(vec![to]),
            PathSegment::Line { to } => pieces.last_mut().unwrap().push(to),
            other => panic!("{other:?}"),
        }
    }
    pieces
}

#[test]
fn offsets_match_the_shared_cases() {
    let fixture = fixture();
    for row in fixture["cases"].as_array().unwrap() {
        let pieces = run(&fixture, row);
        let expected: Vec<Vec<[f64; 2]>> = serde_json::from_value(row["pieces"].clone()).unwrap();
        assert_eq!(pieces.len(), expected.len(), "{row}: {pieces:?}");
        for (own, other) in pieces.iter().zip(&expected) {
            assert_eq!(own.len(), other.len(), "{row}: {pieces:?}");
            for (a, b) in own.iter().zip(other) { assert!(span(*a, *b) < row["tolerance"].as_f64().unwrap_or(1e-6), "{row}: {pieces:?}"); }
        }
    }
}

#[test]
fn a_parallel_of_an_arc_is_an_arc_of_another_radius() {
    let fixture = fixture();
    for row in fixture["arcs"].as_array().unwrap() {
        let pieces = run(&fixture, row);
        let Some(radius) = row["radius"].as_f64() else { assert!(pieces.is_empty(), "{row}: {pieces:?}"); continue };
        assert_eq!(pieces.len(), 1, "{row}");
        for p in &pieces[0] { assert!((p[0].hypot(p[1]) - radius).abs() < 0.03, "{row}: {p:?}"); }
    }
}

#[test]
fn nothing_comes_closer_than_the_distance() {
    let fixture = fixture();
    for row in fixture["clearances"].as_array().unwrap() {
        let source: Vec<[f64; 2]> = fixture["paths"][row["path"].as_str().unwrap()].as_array().unwrap().iter().map(|segment| serde_json::from_value(segment["to"].clone()).unwrap()).collect();
        let distance = row["distance"].as_f64().unwrap().abs();
        let pieces = run(&fixture, row);
        assert!(!pieces.is_empty(), "{row}");
        for piece in &pieces {
            for pair in piece.windows(2) {
                for step in 0..=20 {
                    let p = lerp(pair[0], pair[1], f64::from(step) / 20.0);
                    let near = source.windows(2).map(|edge| to_segment(p, edge[0], edge[1])).fold(f64::INFINITY, f64::min);
                    assert!(near > distance - 0.05, "{row}: {p:?} at {near}");
                }
            }
        }
    }
}

#[test]
fn a_job_reports_its_progress() {
    let fixture = fixture();
    let mut job = ParallelJob::new(&path(&fixture, &fixture["cases"].as_array().unwrap().iter().find(|row| row["path"] == "slot").unwrap()), -1.0, StrokeJoin::Miter, 0.01).unwrap();
    assert!(!job.advance(1));
    assert_eq!(job.progress().0, 1);
    while !job.advance(3) {}
    assert_eq!(job.progress().0, job.progress().1);
    assert!(parallel(&path(&fixture, &fixture["cases"][0]), f64::NAN, StrokeJoin::Miter, 0.01).unwrap().is_empty());
}
