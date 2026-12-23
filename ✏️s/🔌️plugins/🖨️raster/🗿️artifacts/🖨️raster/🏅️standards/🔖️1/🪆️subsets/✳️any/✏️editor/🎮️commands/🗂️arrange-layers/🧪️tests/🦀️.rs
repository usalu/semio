//! 🧪️ Shared arrangement vectors: each plan reshapes the tree as written, keeps locks, and undoes to the original.
use super::*;
use protocol::ColdMutation;
use semio_s_artifact_raster_raster_model::layer_transform;
use serde_json::{json, Value};

fn layers(outline: &str) -> Vec<Value> {
    fn parse(tokens: &mut std::iter::Peekable<std::str::Chars<'_>>) -> Vec<Value> {
        let mut parsed = Vec::new();
        loop {
            while tokens.next_if_eq(&' ').is_some() {}
            if tokens.next_if_eq(&']').is_some() || tokens.peek().is_none() { return parsed; }
            let locked = tokens.next_if_eq(&'!').is_some();
            let mut id = String::new();
            while let Some(letter) = tokens.next_if(|letter| !" []".contains(*letter)) { id.push(letter); }
            let group = tokens.next_if_eq(&'[').is_some();
            let mut layer = json!({"kind": if group {"group"} else {"pixel"}, "id": id, "name": id, "visible": true, "opacity": 1, "blendMode": "normal", "transform": {"x": 0.0, "y": 0.0, "a": 1.0, "b": 0.0, "c": 0.0, "d": 1.0}, "mask": null, "locked": locked});
            if group { layer["children"] = Value::Array(parse(tokens)); } else { layer["width"] = json!(2); layer["height"] = json!(2); layer["imageKey"] = Value::Null; }
            parsed.push(layer);
        }
    }
    parse(&mut outline.chars().peekable())
}

fn snapshot(layers: Vec<Value>) -> RasterSnapshot {
    let document = json!({"schema": "s.raster.raster", "id": "arrange", "title": "Arrange", "canvas": {"x": -256.0, "y": -256.0, "width": 512, "height": 512}, "layers": layers});
    semio_framework_pack_json::from_json_str(&document.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
}

fn known(outline: &str, id: &str) -> String {
    if outline.split(|letter| " []!".contains(letter)).any(|token| token == id) { id.into() } else { "G".into() }
}

fn outline_of(layers: &[RasterLayerNode], original: &str) -> String {
    layers.iter().map(|layer| {
        let lock = if semio_s_artifact_raster_raster_model::layer_locked(layer) { "!" } else { "" };
        let id = known(original, layer_node_id(layer));
        match layer { RasterLayerNode::Group { children, .. } => format!("{lock}{id}[{}]", outline_of(children, original)), _ => format!("{lock}{id}") }
    }).collect::<Vec<_>>().join(" ")
}

fn arrangement(row: &Value) -> Arrangement {
    match row["arrangement"].as_str().unwrap() {
        "group" => Arrangement::Group { name: None },
        "ungroup" => Arrangement::Ungroup,
        "raise" => Arrangement::Raise,
        "lower" => Arrangement::Lower,
        "toTop" => Arrangement::ToTop,
        "toBottom" => Arrangement::ToBottom,
        "drop" => Arrangement::Drop { target_id: row["target"].as_str().unwrap().into(), position: row["position"].as_str().unwrap().into() },
        "selectAbove" => Arrangement::SelectAbove { extend: false },
        "selectBelow" => Arrangement::SelectBelow { extend: false },
        "extendAbove" => Arrangement::SelectAbove { extend: true },
        "extendBelow" => Arrangement::SelectBelow { extend: true },
        other => panic!("unknown arrangement {other}"),
    }
}

fn selection(row: &Value) -> Vec<String> { row["selection"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().into()).collect() }

fn selected(emit: &Emit<RasterMutation, RasterConfigMutation>) -> Option<Vec<String>> {
    let semio_framework::kernel::Effect::DispatchAction { args, .. } = emit.effects.first()? else { return None };
    let args: Value = serde_json::from_str(&semio_framework_pack_json::to_string(&semio_framework_pack_json::from_dsl_value(args.as_ref()?))).unwrap();
    let targets: Value = serde_json::from_str(args["targets"].as_str()?).unwrap();
    Some(targets.as_array()?.iter().map(|target| target["id"].as_str().unwrap().into()).collect())
}

fn apply_and_undo(document: &RasterSnapshot, mutations: &[RasterMutation]) -> RasterSnapshot {
    let mut current = document.clone();
    let mut inverses = Vec::new();
    for mutation in mutations {
        inverses.push(mutation.inverse(&current).unwrap());
        let (next, messages) = semio_os_kernel::apply_mutation(&current, mutation).unwrap();
        assert!(messages.is_empty(), "{messages:?}");
        current = next;
    }
    let mut restored = current.clone();
    for inverse in inverses.into_iter().rev().flat_map(|steps| steps.into_iter().rev()) {
        let (next, messages) = semio_os_kernel::apply_mutation(&restored, &inverse).unwrap();
        assert!(messages.is_empty(), "{messages:?}");
        restored = next;
    }
    assert_eq!(&restored, document);
    current
}

#[test]
fn arrangements_reshape_the_tree_and_undo() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let outline = row["outline"].as_str().or(fixture["outline"].as_str()).unwrap();
        let document = snapshot(layers(outline));
        let emit = arrange(&document, &selection(row), &arrangement(row)).unwrap();
        let result = apply_and_undo(&document, &emit.artifact_mutations);
        assert_eq!(outline_of(&result.layers, outline), row["expected"].as_str().unwrap(), "{row}");
        if let Some(expected) = row["selected"].as_array() {
            let chosen: Vec<String> = selected(&emit).unwrap().iter().map(|id| known(outline, id)).collect();
            assert_eq!(json!(chosen), json!(expected), "{row}");
        }
    }
    for row in fixture["errors"].as_array().unwrap() {
        let document = snapshot(layers(row["outline"].as_str().or(fixture["outline"].as_str()).unwrap()));
        let refused = arrange(&document, &selection(row), &arrangement(row)).err().unwrap();
        assert!(format!("{refused:?}").contains(row["code"].as_str().unwrap()), "{row} {refused:?}");
    }
}

#[test]
fn ungrouping_folds_the_group_placement_into_its_children() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let row = &fixture["placement"];
    let mut tree = layers("g[c1]");
    tree[0]["transform"]["x"] = row["groupOffset"][0].clone();
    tree[0]["transform"]["y"] = row["groupOffset"][1].clone();
    tree[0]["children"][0]["transform"]["x"] = row["childOffset"][0].clone();
    tree[0]["children"][0]["transform"]["y"] = row["childOffset"][1].clone();
    let document = snapshot(tree);
    let emit = arrange(&document, &selection(row), &Arrangement::Ungroup).unwrap();
    let result = apply_and_undo(&document, &emit.artifact_mutations);
    let placed = layer_transform(&result.layers[0]);
    assert_eq!(json!([placed.x as i64, placed.y as i64]), row["expected"]);
}

#[test]
fn ungrouping_a_group_that_is_not_neutral_says_what_changes() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["notices"].as_array().unwrap() {
        let mut tree = layers("g[c1 c2]");
        for (key, value) in row["group"].as_object().unwrap() { tree[0][key] = value.clone(); }
        for (key, value) in row["child"].as_object().unwrap() { tree[0]["children"][0][key] = value.clone(); }
        let document = snapshot(tree);
        let selection = vec!["g".to_string()];
        for (language, labels) in [("en", &RasterGroupLabels::NATIVE_EN), ("de", &RasterGroupLabels::NATIVE_DE)] {
            let emit = arrange_localized(&document, &selection, &Arrangement::Ungroup, Some(labels)).unwrap();
            let notice = emit.effects.iter().find_map(|effect| match effect { semio_framework::kernel::Effect::Notify { message } => Some(message.as_str()), _ => None });
            assert_eq!(notice, row[language].as_str(), "{row}");
        }
    }
}
