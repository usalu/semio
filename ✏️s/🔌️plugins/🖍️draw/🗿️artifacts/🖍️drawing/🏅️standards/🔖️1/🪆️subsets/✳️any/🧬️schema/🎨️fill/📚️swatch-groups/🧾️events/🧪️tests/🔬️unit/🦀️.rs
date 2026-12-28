//! 🧪️ Swatch events against the shared cases; every inverse must restore the start.
use super::*;

fn text(value: &serde_json::Value) -> String {
    value.as_str().unwrap().to_string()
}

fn colour(value: &serde_json::Value) -> [f64; 4] {
    std::array::from_fn(|index| value[index].as_f64().unwrap())
}

fn swatch(value: &serde_json::Value) -> Swatch {
    Swatch { id: text(&value["id"]), name: text(&value["name"]), color: colour(&value["color"]), global: value["global"].as_bool().unwrap() }
}

fn swatches(value: &serde_json::Value) -> Vec<Swatch> {
    value.as_array().unwrap().iter().map(swatch).collect()
}

fn placed(value: &serde_json::Value) -> PlacedSwatch {
    PlacedSwatch { group: text(&value["group"]), index: value["index"].as_u64().unwrap() as usize, swatch: swatch(&value["swatch"]) }
}

fn ids(groups: &[SwatchGroup]) -> Vec<String> {
    groups.iter().map(|group| format!("{}:{}", group.id, group.swatches.iter().map(|swatch| swatch.id.as_str()).collect::<Vec<_>>().join(","))).collect()
}

fn group(value: &serde_json::Value) -> SwatchGroup {
    SwatchGroup { id: text(&value["id"]), name: text(&value["name"]), swatches: swatches(&value["swatches"]) }
}

fn event(value: &serde_json::Value) -> SwatchEvent {
    let index = || value["index"].as_u64().unwrap() as usize;
    match value["kind"].as_str().unwrap() {
        "createGroup" => SwatchEvent::CreateGroup { group: group(&value["group"]), index: index() },
        "deleteGroup" => SwatchEvent::DeleteGroup { id: text(&value["id"]) },
        "renameGroup" => SwatchEvent::RenameGroup { id: text(&value["id"]), name: text(&value["name"]) },
        "createSwatches" => SwatchEvent::CreateSwatches { swatches: value["swatches"].as_array().unwrap().iter().map(placed).collect() },
        "deleteSwatches" => SwatchEvent::DeleteSwatches { ids: value["ids"].as_array().unwrap().iter().map(text).collect() },
        "moveSwatch" => SwatchEvent::MoveSwatch { id: text(&value["id"]), group: text(&value["group"]), index: index() },
        "renameSwatch" => SwatchEvent::RenameSwatch { id: text(&value["id"]), name: text(&value["name"]) },
        "recolourSwatch" => SwatchEvent::RecolourSwatch { id: text(&value["id"]), color: colour(&value["color"]) },
        _ => SwatchEvent::SetSwatchGlobal { id: text(&value["id"]), global: value["global"].as_bool().unwrap() },
    }
}

#[test]
fn swatch_events_match_the_shared_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let start: Vec<SwatchGroup> = fixture["start"].as_array().unwrap().iter().map(group).collect();
    for row in fixture["rows"].as_array().unwrap() {
        let event = event(&row["event"]);
        let after = apply_swatch_event(&start, &event).unwrap().unwrap();
        assert_eq!(ids(&after), row["ids"].as_array().unwrap().iter().map(text).collect::<Vec<_>>(), "{event:?}");
        let restored = inverse_swatch_event(&start, &event).iter().fold(after, |groups, undo| apply_swatch_event(&groups, undo).unwrap().unwrap());
        assert_eq!(restored, start, "{event:?}");
    }
    for edit in fixture["edits"].as_array().unwrap() {
        let (mut groups, mut undo) = (start.clone(), Vec::new());
        for row in edit["events"].as_array().unwrap() {
            let event = event(row);
            undo.extend(inverse_swatch_event(&groups, &event));
            groups = apply_swatch_event(&groups, &event).unwrap().unwrap();
        }
        assert_eq!(ids(&groups), edit["ids"].as_array().unwrap().iter().map(text).collect::<Vec<_>>(), "{}", edit["name"]);
        let restored = undo.iter().rev().fold(groups, |groups, event| apply_swatch_event(&groups, event).unwrap().unwrap());
        assert_eq!(restored, start, "{}", edit["name"]);
    }
    for row in fixture["unchanged"].as_array().unwrap() {
        assert_eq!(apply_swatch_event(&start, &event(row)), Ok(None), "{row}");
        assert!(inverse_swatch_event(&start, &event(row)).is_empty());
    }
    for row in fixture["refused"].as_array().unwrap() {
        let refusal = apply_swatch_event(&start, &event(&row["event"])).unwrap_err();
        let name = format!("{refusal:?}");
        assert_eq!(format!("{}{}", name[..1].to_lowercase(), &name[1..]), text(&row["refusal"]), "{row}");
    }
}
