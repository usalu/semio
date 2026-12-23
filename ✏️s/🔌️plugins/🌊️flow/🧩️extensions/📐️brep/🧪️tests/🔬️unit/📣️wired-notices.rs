//! 📣️ Wired notices: every adjusting brep operator reports its adjustment, in English and German.

use super::*;

fn triple(value: &serde_json::Value) -> [f64; 3] {
    std::array::from_fn(|axis| value[axis].as_f64().unwrap())
}

fn list(entries: impl Iterator<Item = Dictionary>) -> Dictionary {
    entries.enumerate().fold(Dictionary::with_schema("list"), |list, (index, entry)| list.insert(index.to_string(), Value::Dictionary(entry)))
}

fn points(values: &serde_json::Value) -> Dictionary {
    list(values.as_array().unwrap().iter().map(|value| {
        point_dictionary(triple(value))
    }))
}

fn argument(registry: &Registry, value: &serde_json::Value) -> Value {
    if let Some(number) = value.as_f64() {
        return Value::Dictionary(number_dictionary(number));
    }
    if value.is_array() {
        return Value::Dictionary(points(value));
    }
    let (kind, content) = value.as_object().unwrap().iter().next().unwrap();
    let built = |operator: &str, input: Dictionary, channel: &str| registry.dispatch_cold(operator, input).unwrap().get(channel).and_then(Value::as_dictionary).cloned().unwrap();
    let cube = |size: &serde_json::Value| {
        let [width, depth, height] = triple(size);
        built("brep.prim3d.box", Dictionary::new().insert("width", Value::Dictionary(number_dictionary(width))).insert("depth", Value::Dictionary(number_dictionary(depth))).insert("height", Value::Dictionary(number_dictionary(height))), "solid")
    };
    Value::Dictionary(match kind.as_str() {
        "point" => point_dictionary(triple(content)),
        "vector" => vector_dictionary(triple(content)),
        "box" => cube(content),
        "line" => built("brep.curve.line", Dictionary::new().insert("start", Value::Dictionary(point_dictionary(triple(&content[0])))).insert("end", Value::Dictionary(point_dictionary(triple(&content[1])))), "curve"),
        "grid" => built("brep.surf.nurbsGrid", Dictionary::new().insert("points", Value::Dictionary(points(content))).insert("rows", Value::Dictionary(number_dictionary(2.0))).insert("degreeU", Value::Dictionary(number_dictionary(1.0))).insert("degreeV", Value::Dictionary(number_dictionary(1.0))), "surface"),
        "edgeOf" | "faceOf" => {
            let solid = cube(&content["box"]);
            let parts = registry.dispatch_cold("brep.brep", Dictionary::new().insert("brep", Value::Dictionary(solid)).insert("edgeLabels", Value::Dictionary(text_dictionary("[]"))).insert("faceLabels", Value::Dictionary(text_dictionary("[]"))).insert("sourceHandle", Value::Dictionary(text_dictionary("")))).unwrap();
            let part = if kind == "edgeOf" { "edge" } else { "face" };
            let edge = parts.get(part).and_then(Value::as_dictionary).and_then(|edges| edges.get("0")).and_then(Value::as_dictionary).cloned().unwrap();
            list(std::iter::once(edge))
        }
        "file" => {
            assert_eq!(content, "two-boxes");
            text_dictionary(include_str!("🧫️two-boxes.step"))
        }
        other => panic!("unknown fixture value {other}"),
    })
}

#[semio_framework_async_macros::async_test]
async fn every_wired_operator_reports_its_adjustment() {
    let _serial = test_serial().await;
    let mut registry = Registry::new();
    register(&mut registry, geometry_session());
    let registry = neural_engine::ColdOwner::new(registry);
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️wired-notices.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let operator = case["operator"].as_str().unwrap();
        let input = case["inputs"].as_object().unwrap().iter().fold(Dictionary::new(), |input, (name, value)| input.insert(name.clone(), argument(&registry, value)));
        let output = registry.dispatch_cold(operator, input).unwrap_or_else(|error| panic!("{operator}: {error:?}"));
        let notices = neural_engine::output_notices(&output);
        let found: Vec<&str> = notices.iter().map(|found| found.notice.code.as_str()).collect();
        assert_eq!(found, [case["code"].as_str().unwrap()], "{operator}");
        assert!(notices.iter().all(|found| !found.notice.text.en.is_empty() && !found.notice.text.de.is_empty()), "{operator}");
    }
}
