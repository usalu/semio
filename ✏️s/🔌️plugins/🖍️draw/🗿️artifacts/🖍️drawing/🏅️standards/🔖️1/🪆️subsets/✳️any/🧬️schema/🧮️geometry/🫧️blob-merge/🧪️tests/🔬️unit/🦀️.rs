//! 🧪️ Blob merge targets against the shared cases.
use super::*;

#[test]
fn targets_match_the_shared_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let four = |value: &serde_json::Value| -> [f64; 4] { std::array::from_fn(|at| value[at].as_f64().unwrap()) };
    let candidates: Vec<Candidate> = fixture["candidates"].as_array().unwrap().iter().map(|row| Candidate {
        id: row["id"].as_str().unwrap().to_string(),
        locked: row["locked"].as_bool().unwrap(),
        visible: row["visible"].as_bool().unwrap(),
        fill: (!row["fill"].is_null()).then(|| four(&row["fill"])),
        stroked: row["stroked"].as_bool().unwrap(),
        plain: row["plain"].as_bool().unwrap(),
        bounds: four(&row["bounds"]),
    }).collect();
    for row in fixture["strokes"].as_array().unwrap() {
        let expected: Vec<String> = row["ids"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_string()).collect();
        assert_eq!(targets(&candidates, four(&row["fill"]), four(&row["bounds"])), expected, "{row}");
    }
    assert!(targets(&candidates, four(&fixture["strokes"][0]["fill"]), [f64::NAN, 0.0, 1.0, 1.0]).is_empty());
    let view = &fixture["view"];
    let [a, b, c, d, e, f] = crate::inverse(std::array::from_fn(|at| view["matrix"][at].as_f64().unwrap())).unwrap();
    let points: Vec<[f64; 2]> = view["screen"].as_array().unwrap().iter().map(|row| { let (x, y) = (row[0].as_f64().unwrap(), row[1].as_f64().unwrap()); [a * x + c * y + e, b * x + d * y + f] }).collect();
    let low = points.iter().fold([f64::INFINITY; 2], |low, point| [low[0].min(point[0]), low[1].min(point[1])]);
    let high = points.iter().fold([f64::NEG_INFINITY; 2], |high, point| [high[0].max(point[0]), high[1].max(point[1])]);
    let expected: Vec<String> = view["ids"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_string()).collect();
    assert_eq!(targets(&candidates, four(&view["fill"]), [low[0], low[1], high[0] - low[0], high[1] - low[1]]), expected);
}

