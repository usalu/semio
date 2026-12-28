//! 🧪️ Placement and its checks against the shared cases.
use super::*;
use semio_s_artifact_draw_drawing_model::identity::DrawingIdentity;
use semio_s_artifact_draw_drawing_model::{create_drawing_boolean_layer, create_drawing_group_layer, create_drawing_path_layer, default_drawing_document, StrokeStyle};
use serde_json::{json, Value};

fn color(name: &str) -> [f64; 4] {
    match name { "red" => [1.0, 0.0, 0.0, 1.0], "green" => [0.0, 1.0, 0.0, 1.0], _ => [0.0, 0.0, 1.0, 1.0] }
}

fn text(value: &Value) -> String {
    value.as_str().unwrap().to_string()
}

fn node(layer: &Value) -> DrawingLayerNode {
    let identity = DrawingIdentity::admit(text(&layer["id"]).into()).unwrap();
    let mut node = match layer["kind"].as_str().unwrap() {
        "group" => create_drawing_group_layer(identity, ""),
        "boolean" => create_drawing_boolean_layer(identity, "", "union", layer["operands"].as_array().unwrap().iter().map(|id| text(id).into()).collect()),
        _ => create_drawing_path_layer(identity, "", Default::default()),
    };
    if let DrawingLayerNode::Group(group) = &mut node { group.children = layer["children"].as_array().unwrap().iter().map(self::node).collect(); }
    let base = layer_base_mut(&mut node);
    base.transform.x = layer["x"].as_f64().unwrap();
    base.attributes.fill = layer["fill"].as_str().map(|name| FillStyle::Solid { color: color(name) });
    base.attributes.stroke = layer["stroke"].as_f64().map(|width| serde_json::from_value::<StrokeStyle>(json!({"color": [0, 0, 0, 1], "width": width, "cap": "butt", "join": "miter"})).unwrap());
    node
}

fn apply(mut layers: Vec<Value>, edit: &Value) -> Vec<Value> {
    if let Some(set) = edit["set"].as_str() {
        for layer in &mut layers {
            if layer["id"] == set {
                for (key, value) in edit.as_object().unwrap() { if key != "set" { layer[key.as_str()] = value.clone(); } }
            } else if let Some(children) = layer["children"].as_array().cloned() {
                layer["children"] = Value::Array(apply(children, edit));
            }
        }
        return layers;
    }
    let at = layers.iter().position(|layer| layer["id"] == edit["move"]).unwrap();
    let moved = layers.remove(at);
    match edit["into"].as_str() {
        Some(into) => layers.iter_mut().find(|layer| layer["id"] == into).unwrap()["children"].as_array_mut().unwrap().push(moved),
        None => layers.insert(edit["to"].as_u64().unwrap() as usize, moved),
    }
    layers
}

fn planned(row: &Value) -> Planned {
    let list = |value: &Value| value.as_array().map(|items| items.iter().map(text).collect::<Vec<_>>()).unwrap_or_default();
    let places = |value: &Value| value.as_array().map(|items| items.iter().map(|item| item.as_u64().unwrap() as usize).collect::<Vec<_>>()).unwrap_or_default();
    let mut planned = Planned::new(list(&row["sources"]));
    planned.deleted = list(&row["deleted"]);
    planned.selected = places(&row["selected"]);
    planned.ordered = row["ordered"].as_bool().unwrap_or(false);
    planned.groups = places(&row["groups"]);
    planned.color = row["color"].as_str().map(color);
    for draft in row["creates"].as_array().unwrap() {
        let place = |value: &Value| value.as_u64().map(|at| at as usize);
        planned.drafts.push(Draft { node: node(&json!({"id": draft["id"], "kind": "path", "x": 0})), owner: place(&draft["owner"]), anchor: place(&draft["anchor"]) });
    }
    planned
}

#[test]
fn every_round_matches_the_shared_cases() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        for round in row["rounds"].as_array().unwrap() {
            let layers = round["edits"].as_array().unwrap().iter().fold(fixture["layers"].as_array().unwrap().clone(), apply);
            let mut document = default_drawing_document("doc", None);
            document.layers = layers.iter().map(node).collect();
            let planned = planned(&row["planned"]);
            let refused = planned.check(&document).err().map(|fault| fault.code.to_string());
            assert_eq!(refused.as_deref(), round["refused"].as_str(), "{} {round}", row["name"]);
            if refused.is_some() { continue; }
            let (mutations, _) = planned.place(&document).unwrap();
            let created: Vec<Value> = mutations.iter().filter_map(|mutation| match mutation {
                DrawingMutation::CreateLayer(create) => Some(json!({"id": layer_base(&create.layer).id.to_string_owner(), "parent": create.parent_id.as_ref().map(|id| id.to_string_owner()), "index": create.index, "x": layer_base(&create.layer).transform.x as i64})),
                _ => None,
            }).collect();
            assert_eq!(Value::Array(created), round["placed"], "{} {round}", row["name"]);
        }
    }
}
