//! 🧪️ The library against its JSON and the fill against the language-neutral fixtures, whose expectations the `🐍️.py` oracle derives independently.

use super::*;
use serde_json::Value;

const LIBRARY_JSON: &str = include_str!("../../📚️library/🔣️.json");
const FIXTURES: &str = include_str!("../🧫️fixtures/🔣️.json");

fn number(value: &Value) -> f64 {
    value.as_f64().expect("number")
}

fn point(value: &Value) -> [f64; 2] {
    [number(&value[0]), number(&value[1])]
}

fn items(value: &Value) -> &Vec<Value> {
    value.as_array().expect("array")
}

fn run(fill: &mut HatchFill<'_>, budget: usize) -> (Vec<Segment>, Status) {
    let mut out = Vec::new();
    let mut before = 0.0;
    loop {
        let status = fill.step(budget, &mut out);
        assert!(fill.progress() >= before);
        before = fill.progress();
        if status != Status::More {
            return (out, status);
        }
    }
}

#[test]
fn library_matches_its_json() {
    let json: Value = serde_json::from_str(LIBRARY_JSON).expect("library");
    let patterns = items(&json["patterns"]);
    assert_eq!(patterns.len(), LIBRARY.len());
    for (expected, actual) in patterns.iter().zip(LIBRARY) {
        assert_eq!(expected["id"], actual.id);
        assert_eq!(expected["name"]["en"], actual.name(Language::En));
        assert_eq!(expected["name"]["de"], actual.name(Language::De));
        assert_eq!(expected["scale"] == "paper", actual.scale == PatternScale::Paper);
        assert_eq!(expected["solid"], actual.solid);
        assert_eq!(items(&expected["families"]).len(), actual.families.len());
        for (json, family) in items(&expected["families"]).iter().zip(actual.families) {
            assert_eq!(number(&json["angle"]), family.angle);
            assert_eq!(point(&json["origin"]), family.origin);
            assert_eq!(number(&json["shift"]), family.shift);
            assert_eq!(number(&json["spacing"]), family.spacing);
            assert_eq!(items(&json["dashes"]).iter().map(number).collect::<Vec<_>>(), family.dashes);
        }
    }
}

#[test]
fn fixtures_fill_alike_in_any_chunk_size() {
    let json: Value = serde_json::from_str(FIXTURES).expect("fixtures");
    for case in items(&json["cases"]) {
        let id = case["id"].as_str().expect("id");
        let pattern = find(case["pattern"].as_str().expect("pattern")).expect("known pattern");
        let rings: Vec<Vec<[f64; 2]>> = items(&case["rings"]).iter().map(|ring| items(ring).iter().map(point).collect()).collect();
        let placement = Placement { scale: number(&case["placement"]["scale"]), origin: point(&case["placement"]["origin"]), angle: number(&case["placement"]["angle"]) };
        let cap = case["cap"].as_u64().expect("cap") as usize;
        let fill = || HatchFill::new(pattern, &rings, placement, cap).expect("valid");
        let (segments, status) = run(&mut fill(), usize::MAX);
        assert_eq!(run(&mut fill(), 1), (segments.clone(), status), "{id}");
        assert_eq!(run(&mut fill(), 7), (segments.clone(), status), "{id}");
        assert_eq!(segments.len() as u64, case["expected"]["segments"].as_u64().expect("segments"), "{id}");
        assert_eq!(status == Status::Capped, case["expected"]["capped"].as_bool().expect("capped"), "{id}");
        if status == Status::Done {
            let length: f64 = segments.iter().map(|s| (s.to[0] - s.from[0]).hypot(s.to[1] - s.from[1])).sum();
            let expected = number(&case["expected"]["length"]);
            assert!((length - expected).abs() <= 1e-6 * expected.max(1.0), "{id}: {length} != {expected}");
        }
    }
}

#[test]
fn invalid_input_is_refused() {
    let square = vec![vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]];
    let placement = Placement { scale: 1.0, origin: [0.0, 0.0], angle: 0.0 };
    let refuse = |spacing: f64, dashes: &[f64], placement: Placement| {
        let families = [LineFamily { angle: 0.0, origin: [0.0, 0.0], shift: 0.0, spacing, dashes }];
        let pattern = Pattern { id: "probe", name_en: "Probe", name_de: "Probe", scale: PatternScale::Model, solid: false, families: &families };
        HatchFill::new(&pattern, &square, placement, 10).err()
    };
    assert_eq!(refuse(0.0, &[], placement), Some(HatchError::Spacing));
    assert_eq!(refuse(1.0, &[0.0], placement), Some(HatchError::Dashes));
    assert_eq!(refuse(1e-15, &[], placement), Some(HatchError::TooFine));
    assert_eq!(refuse(1.0, &[], Placement { scale: 0.0, ..placement }), Some(HatchError::NotFinite));
}

#[test]
fn paper_patterns_scale_with_the_drawing() {
    assert_eq!(PatternScale::Paper.unit(100.0), 0.1);
    assert_eq!(PatternScale::Model.unit(100.0), 1.0);
}
