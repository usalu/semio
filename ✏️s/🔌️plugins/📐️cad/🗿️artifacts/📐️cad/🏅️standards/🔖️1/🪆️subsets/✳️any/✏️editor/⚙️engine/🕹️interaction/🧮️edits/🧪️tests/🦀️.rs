//! 📏️ The viewport's bounded outline keeps the existing ordered segments and a share for sparse later results.

use super::{preview_segments, Point};
use semio_framework_value::DslValue;

fn segment(object: usize, order: usize) -> [Point; 2] {
    let (x, y) = (order as f64, object as f64 * 10.0);
    [[x, y, 0.0], [x + 1.0, y, 0.0]]
}

#[test]
fn preview_segments_are_fair_and_keep_the_existing_order() {
    let source = include_str!("segments.json");
    let parsed = semio_framework_pack_json::parse(source, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture");
    let fixture = semio_framework_pack_json::to_dsl_value(&parsed);
    for case in fixture.get("cases").and_then(DslValue::as_array).expect("cases") {
        let counts = |field: &str| {
            case.get(field).and_then(DslValue::as_array).expect(field).iter().map(|count| count.as_u64().expect("count") as usize).collect::<Vec<_>>()
        };
        let limit = case.get("limit").and_then(DslValue::as_u64).expect("limit") as usize;
        let object_lines = |counts: Vec<usize>| counts.into_iter().enumerate().map(|(object, count)| (0..count).map(move |order| segment(object, order)));
        let actual = preview_segments(object_lines(counts("available")), limit);
        let expected = object_lines(counts("visible")).flatten().collect::<Vec<_>>();
        let name = case.get("name").and_then(DslValue::as_str).expect("name");
        assert_eq!(actual, expected, "{name}");
    }
}

#[test]
fn dense_tails_are_not_consumed() {
    let produced = std::cell::Cell::new(0);
    let segments = |object| {
        let produced = &produced;
        (0..1_000_000).map(move |order| {
            produced.set(produced.get() + 1);
            segment(object, order)
        })
    };
    let selected = preview_segments([segments(0), segments(1), segments(2)], 32);
    assert_eq!(selected.len(), 32);
    assert!(produced.get() < 65, "generated {} segments", produced.get());
}
