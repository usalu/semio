//! 🧪️ Group edits, refusals, bounds and the paints they change against the shared cases.
use super::*;
use serde_json::Value;

fn text(value: &Value) -> String {
    value.as_str().unwrap().to_string()
}

fn color(value: &Value) -> [f64; 4] {
    std::array::from_fn(|index| value[index].as_f64().unwrap())
}

fn swatch(value: &Value) -> Swatch {
    Swatch { id: text(&value["id"]), name: text(&value["name"]), color: color(&value["color"]), global: value["global"].as_bool().unwrap() }
}

fn paint(value: &Value) -> LinkedPaint {
    LinkedPaint { layer: text(&value["layer"]), slot: slot(&value["slot"]), color: color(&value["color"]), swatch: value["swatch"].as_str().map(str::to_string) }
}

fn slot(value: &Value) -> PaintSlot {
    match value.as_str() {
        Some("fill") => PaintSlot::Fill,
        Some(_) => PaintSlot::Stroke,
        None => PaintSlot::Stop(value.as_u64().unwrap() as usize),
    }
}

fn operation(value: &Value) -> SwatchOperation {
    let id = || text(&value["id"]);
    let name = || text(&value["name"]);
    let group = || text(&value["group"]);
    match value["kind"].as_str().unwrap() {
        "addGroup" => SwatchOperation::AddGroup { id: id(), name: name() },
        "renameGroup" => SwatchOperation::RenameGroup { id: id(), name: name() },
        "removeGroup" => SwatchOperation::RemoveGroup { id: id() },
        "addSwatch" => SwatchOperation::AddSwatch { group: group(), swatch: swatch(&value["swatch"]) },
        "renameSwatch" => SwatchOperation::RenameSwatch { id: id(), name: name() },
        "recolourSwatch" => SwatchOperation::RecolourSwatch { id: id(), color: color(&value["color"]) },
        "setSwatchGlobal" => SwatchOperation::SetSwatchGlobal { id: id(), global: value["global"].as_bool().unwrap() },
        "removeSwatch" => SwatchOperation::RemoveSwatch { id: id() },
        "moveSwatch" => SwatchOperation::MoveSwatch { id: id(), group: group(), index: value["index"].as_u64().unwrap() as usize },
        _ => SwatchOperation::AddColours { group: group(), colours: value["colours"].as_array().unwrap().iter().map(|entry| (text(&entry[0]), color(&entry[1]))).collect() },
    }
}

#[test]
fn swatch_groups_match_the_shared_cases() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let start: Vec<SwatchGroup> = fixture["start"].as_array().unwrap().iter().map(|group| SwatchGroup { id: text(&group["id"]), name: text(&group["name"]), swatches: group["swatches"].as_array().unwrap().iter().map(swatch).collect() }).collect();
    let paints: Vec<LinkedPaint> = fixture["paints"].as_array().unwrap().iter().map(paint).collect();
    for row in fixture["operations"].as_array().unwrap() {
        let result = apply_swatch_operation(&start, &operation(&row["operation"]));
        if let Some(refusal) = row["refusal"].as_str() {
            assert_eq!(format!("{:?}", result.unwrap_err()).to_lowercase(), refusal.to_lowercase(), "{row}");
            continue;
        }
        let groups = result.unwrap();
        let ids: Vec<String> = groups.iter().map(|group| format!("{}:{}", group.id, group.swatches.iter().map(|swatch| swatch.id.as_str()).collect::<Vec<_>>().join(","))).collect();
        assert_eq!(ids, row["ids"].as_array().unwrap().iter().map(text).collect::<Vec<_>>(), "{row}");
        assert_eq!(groups.iter().map(|group| group.name.clone()).collect::<Vec<_>>(), row["names"].as_array().unwrap().iter().map(text).collect::<Vec<_>>(), "{row}");
        if let Some(added) = row["added"].as_str() {
            assert_eq!(groups[0].swatches.last().unwrap().name, added);
        }
        let expected: Vec<LinkedPaint> = row["updates"].as_array().unwrap().iter().map(paint).collect();
        assert_eq!(settle_paints(&groups, &paints), Ok(expected), "{row}");
    }
    for row in fixture["concurrent"].as_array().unwrap() {
        let settled = paint(&row["settled"]);
        let operations: Vec<SwatchOperation> = row["swatch"].as_array().unwrap().iter().map(operation).collect();
        let after = operations.iter().fold(start.clone(), |groups, operation| apply_swatch_operation(&groups, operation).unwrap());
        assert_eq!(settle_paint(&after, &paint(&row["paint"])), settled, "swatch first: {row}");
        let mut groups = start.clone();
        let mut shown = settle_paint(&groups, &paint(&row["paint"]));
        for operation in &operations {
            groups = apply_swatch_operation(&groups, operation).unwrap();
            shown = settle_paints(&groups, std::slice::from_ref(&shown)).unwrap().pop().unwrap_or(shown);
        }
        assert_eq!(shown, settled, "paint first: {row}");
    }
    assert_eq!(resolve_swatch(&start, "paper").unwrap().name, "Paper");
    assert!(resolve_swatch(&start, "gone").is_none());
    let mut groups = Vec::new();
    for index in 0..SWATCH_GROUP_CAPACITY {
        groups = apply_swatch_operation(&groups, &SwatchOperation::AddGroup { id: format!("g{index}"), name: "G".into() }).unwrap();
    }
    assert_eq!(apply_swatch_operation(&groups, &SwatchOperation::AddGroup { id: "more".into(), name: "G".into() }), Err(SwatchRefusal::GroupsFull));
    let colours = (0..SWATCH_CAPACITY).map(|index| (format!("s{index}"), [(index % 256) as f64 / 255.0, (index / 256) as f64 / 255.0, 0.0, 1.0])).collect();
    groups = apply_swatch_operation(&groups, &SwatchOperation::AddColours { group: "g0".into(), colours }).unwrap();
    assert_eq!(apply_swatch_operation(&groups, &SwatchOperation::AddColours { group: "g1".into(), colours: vec![("over".into(), [0.0, 0.0, 1.0, 1.0])] }), Err(SwatchRefusal::SwatchesFull));
    assert_eq!(settle_paints(&start, &vec![paints[0].clone(); PAINT_LINK_CAPACITY + 1]), Err(SwatchRefusal::TooManyLinks));
}
