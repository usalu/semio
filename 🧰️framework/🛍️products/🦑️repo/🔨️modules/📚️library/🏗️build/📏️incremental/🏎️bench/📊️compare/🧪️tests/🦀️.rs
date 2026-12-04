use super::*;

fn normalize(value: &mut Value) {
    match value {
        Value::Array(values) => values.iter_mut().for_each(normalize),
        Value::Object(object) => object.values_mut().for_each(normalize),
        Value::Number(raw) => *raw = number(raw.as_f64().unwrap()).unwrap(),
        _ => {}
    }
}

#[test]
fn comparison_and_history_match_the_shared_independent_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for case in rows(&fixture["comparisons"]) {
        let actual = compare(&case["slos"], &case["current"], &case["baseline"]);
        let mut expected = case["comparison"].clone();
        normalize(&mut expected);
        assert_eq!(serde_json::to_value(actual).unwrap(), expected, "{}", case["name"]);
        StoredReport::parse(&case["current"].to_string()).unwrap();
        StoredReport::parse(&case["baseline"].to_string()).unwrap();
    }
    let history = rows(&fixture["history"]);
    let names = || rows(&history[0]["files"]).iter().map(text).map(Ok::<_, std::convert::Infallible>);
    let (latest, older) = history_pair(names(), text(&history[0]["hostClass"])).unwrap().unwrap();
    assert_eq!((latest.as_str(), older.as_str()), (text(&history[0]["latest"]), text(&history[1]["latest"])));
    assert_eq!(history_pair(names(), text(&history[3]["hostClass"])).unwrap(), None);
    assert_eq!(history_pair(names(), text(&history[4]["hostClass"])).unwrap(), None);
}
