//! 🧪️ Pages, state steps, keys and pointer zones against the shared cases.

use super::*;
use serde_json::Value;

fn page(value: &Value) -> [f64; 4] {
    std::array::from_fn(|at| value[at].as_f64().unwrap())
}

fn event(name: &str, at: usize) -> PresentationEvent {
    match name {
        "start" => PresentationEvent::Start(at),
        "next" => PresentationEvent::Next,
        "previous" => PresentationEvent::Previous,
        "first" => PresentationEvent::First,
        "last" => PresentationEvent::Last,
        "goTo" => PresentationEvent::GoTo(at),
        _ => PresentationEvent::Exit,
    }
}

#[test]
fn presentation_matches_the_shared_cases() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let index = |value: &Value| value.as_u64().map(|at| at as usize);
    for row in fixture["pages"].as_array().unwrap() {
        let artboards: Vec<_> = row["artboards"].as_array().unwrap().iter().map(page).collect();
        let drawing = (!row["drawing"].is_null()).then(|| page(&row["drawing"]));
        assert_eq!(presentation_pages(&artboards, drawing), row["expected"].as_array().unwrap().iter().map(page).collect::<Vec<_>>(), "{row}");
    }
    for row in fixture["steps"].as_array().unwrap() {
        let asked = event(row["event"].as_str().unwrap(), index(&row["at"]).unwrap_or(0));
        assert_eq!(presentation_step(index(&row["page"]), index(&row["count"]).unwrap(), asked), index(&row["expected"]), "{row}");
    }
    for row in fixture["keys"].as_array().unwrap() {
        let expected = row["event"].as_str().map(|name| event(name, 0));
        assert_eq!(presentation_key(row["key"].as_str().unwrap(), row["shift"].as_bool().unwrap()), expected, "{row}");
    }
    for row in fixture["pointers"].as_array().unwrap() {
        let expected = row["event"].as_str().map(|name| event(name, 0));
        let button = row["button"].as_i64().unwrap() as i16;
        assert_eq!(presentation_pointer(row["x"].as_f64().unwrap(), row["width"].as_f64().unwrap(), button), expected, "{row}");
    }
    assert_eq!(PRESENTATION_PADDING_PX, fixture["padding"].as_f64().unwrap());
}
