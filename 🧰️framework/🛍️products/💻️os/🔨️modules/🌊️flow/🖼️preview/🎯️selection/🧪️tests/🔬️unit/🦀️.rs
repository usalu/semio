use super::*;
use semio_framework_pack_json::{JsonMemberPolicy, Value};

fn strings(value: &Value) -> Vec<String> {
    value.as_array().unwrap().iter().map(|entry| entry.as_str().unwrap().to_owned()).collect()
}

#[test]
fn shown_items_follow_the_language_neutral_cases() {
    let fixture = semio_framework_pack_json::parse(include_str!("../../../🧫️fixtures/🖼️selection/🔣️.json"), JsonMemberPolicy::Reject).unwrap();
    for case in fixture.get("cases").unwrap().as_array().unwrap() {
        let widgets = strings(case.get("widgets").unwrap());
        let widgets: Vec<_> = widgets.iter().map(String::as_str).collect();
        let shown = preview_shown_widgets(&widgets, &strings(case.get("previewOff").unwrap()), &strings(case.get("selected").unwrap()));
        let (surface, shapes) = preview_shapes(case.get("eval").unwrap(), &shown);
        let items: Vec<_> = shapes.iter().map(|shape| format!("{}@{}#{}:{}", shape.widget, shape.item.channel, shape.item.index, shape.kind())).collect();
        let expected = case.get("expected").unwrap();
        let name = case.get("name").and_then(Value::as_str).unwrap();
        assert_eq!(Some(surface.name()), expected.get("mode").and_then(Value::as_str), "{name}");
        assert_eq!(items, strings(expected.get("items").unwrap()), "{name}");
    }
}
