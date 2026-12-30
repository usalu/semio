/// 🚧️ One document of the shared table at or beyond the range of the model.
pub struct RangeCase {
    pub id: String,
    pub document: Iso16757Snapshot,
    pub expect: Vec<serde_json::Value>,
    pub undrawn: Vec<String>,
}

/// 🚧️ The documents of the table: its cases, then every number of the document at 0, 1, 1e9 and its largest value. A number the reader refuses gives no document.
pub fn range_cases() -> (std::time::Duration, Vec<RangeCase>) {
    use serde_json::{json, Value};
    const X: &str = "x";
    let read = |text: &str| -> Value { serde_json::from_str(text).expect("JSON") };
    let table = read(include_str!("🔣️.json"));
    let base = read(include_str!("../🧬️mutations/🚦️change-script-limits/✅apply/🔣️.before.json"));
    let list = |value: &Value| value.as_array().cloned().unwrap_or_default();
    let with_shape = |tree: &mut Value, id: &str, shape: Value| {
        let mut object = tree["geometry"]["objects"][table["objects"].as_str().expect("objects")].clone();
        object["id"] = json!(id);
        object["shape"] = shape;
        object["symbolic"] = Value::Null;
        object["parameterBindings"] = json!({});
        tree["geometry"]["objects"][id] = object;
    };
    let edit = |tree: &mut Value, at: &str, value: Value| *tree.pointer_mut(at).unwrap_or_else(|| panic!("{at}")) = value;
    let mut cases = Vec::new();
    for case in list(&table["cases"]) {
        let mut tree = base.clone();
        if case["shape"].is_object() {
            with_shape(&mut tree, X, case["shape"].clone());
        }
        if let Some(count) = case["references"]["count"].as_u64() {
            let times = case["references"]["times"].as_u64().expect("times");
            with_shape(&mut tree, "x-0", table["shape"]["children"][0].clone());
            for step in 1..count {
                let node = json!({ "node": "reference", "geometryId": format!("x-{}", step - 1) });
                let shape = if times == 1 { node } else { json!({ "node": "boolean", "operator": "Union", "children": vec![node; times as usize] }) };
                with_shape(&mut tree, if step + 1 == count { X.to_owned() } else { format!("x-{step}") }.as_str(), shape);
            }
        }
        if let Some(times) = case["script"]["times"].as_u64() {
            let part = |name: &str| case["script"][name].as_str().expect("script part");
            edit(&mut tree, "/partNumberRule/source", json!(part("open").repeat(times as usize) + part("middle") + &part("close").repeat(times as usize)));
        }
        for change in list(&case["edits"]) {
            edit(&mut tree, change["at"].as_str().expect("at"), change["value"].clone());
        }
        let id = case["id"].as_str().expect("id").to_owned();
        let document = serde_json::from_value(tree).unwrap_or_else(|error| panic!("{id}: {error}"));
        cases.push(RangeCase { id, document, expect: list(&case["expect"]), undrawn: list(&case["undrawn"]).iter().map(|id| id.as_str().expect("object").to_owned()).collect() });
    }
    let mut start = base;
    with_shape(&mut start, X, table["shape"].clone());
    let mut numbers = Vec::new();
    number_places(&start, String::new(), &mut numbers);
    for (at, whole) in numbers {
        for value in list(&table["extremes"][if whole { "whole" } else { "real" }]) {
            let mut tree = start.clone();
            edit(&mut tree, &at, value.clone());
            if let Ok(document) = serde_json::from_value(tree) {
                cases.push(RangeCase { id: format!("{at} = {value}"), document, expect: Vec::new(), undrawn: Vec::new() });
            }
        }
    }
    (std::time::Duration::from_secs(table["seconds"].as_u64().expect("seconds")), cases)
}

fn number_places(node: &serde_json::Value, at: String, out: &mut Vec<(String, bool)>) {
    match node {
        serde_json::Value::Number(number) => out.push((at, !number.is_f64())),
        serde_json::Value::Array(entries) => entries.iter().enumerate().for_each(|(index, entry)| number_places(entry, format!("{at}/{index}"), out)),
        serde_json::Value::Object(entries) => entries.iter().for_each(|(name, entry)| number_places(entry, format!("{at}/{name}"), out)),
        _ => {}
    }
}
