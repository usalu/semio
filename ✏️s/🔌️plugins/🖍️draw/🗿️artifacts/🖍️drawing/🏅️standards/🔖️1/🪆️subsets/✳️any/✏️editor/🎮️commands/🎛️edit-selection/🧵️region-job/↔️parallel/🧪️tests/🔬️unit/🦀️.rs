//! 🧪️ The offset step against the shared cases; end points are closed forms.
use super::*;
use serde_json::Value;

#[test]
fn steps_match_the_shared_cases() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let path: Vec<PathSegment> = serde_json::from_value(row["path"].clone()).unwrap();
        let mut step = Parallel::new(&path, row["distance"].as_f64().unwrap(), StrokeJoin::parse(row["join"].as_str().unwrap()).unwrap(), fixture["tolerance"].as_f64().unwrap()).unwrap();
        while !step.advance() {}
        assert_eq!(step.progress(), (1, 1));
        let ends: Vec<[f64; 2]> = serde_json::from_value(row["ends"].clone()).unwrap();
        let Some(PathSegment::Move { to }) = step.segments.first() else { panic!("{row}: {:?}", step.segments) };
        assert!((to[0] - ends[0][0]).hypot(to[1] - ends[0][1]) < 0.06, "{row}: {to:?}");
        let last = match step.segments.last().unwrap() { PathSegment::Line { to } | PathSegment::Cubic { to, .. } => *to, other => panic!("{other:?}") };
        assert!((last[0] - ends[1][0]).hypot(last[1] - ends[1][1]) < 0.06, "{row}: {last:?}");
    }
}
