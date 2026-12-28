//! 🧩️ Puzzle catalog physical projection.
use semio_s_artifact_block_2d_model::Block2dSnapshot;
use semio_framework_pack_json::Value;
/// 🌉️ Projects the authored block kind, geometry and handle templates into the Puzzle catalog.
pub fn puzzle2d_manifest_fragment(definition: &Block2dSnapshot) -> Value {
    use semio_framework_pack_json::{Object, json};
    let identity = &definition.node_kind;
    let port_kinds: Vec<Value> = definition.handle_kinds.iter().map(|kind| json!({
        "id": kind.id.as_str(),
        "catalogId": identity.id.as_str(),
        "name": kind.name.as_str(),
        "label": kind.label.as_str(),
        "presentation": { "color": kind.color.as_str(), "defaultWireKind": kind.default_wire_kind.as_str() },
    })).collect();
    let handles: Vec<Value> = definition.handles.iter().map(|handle| json!({
        "id": handle.id.as_str(), "handleKind": handle.handle_kind.as_str(), "angle": handle.angle, "radius": handle.radius,
    })).collect();
    let authored = &definition.presentation;
    let mut presentation = Object::new();
    for (field, value) in [
        ("shape", authored.shape.as_deref().map(Value::from)),
        ("radius", authored.radius.map(Value::from)),
        ("width", authored.width.map(Value::from)),
        ("height", authored.height.map(Value::from)),
        ("color", authored.color.as_deref().map(Value::from)),
        ("iconKind", authored.icon_kind.as_deref().map(Value::from)),
        ("icon", identity.icon.as_deref().map(Value::from)),
    ] {
        if let Some(value) = value {
            presentation.insert(field, value);
        }
    }
    presentation.insert("handles", Value::Array(handles));
    let attributes: Vec<Value> = definition.attributes.iter().enumerate().map(|(index, attribute)| {
        let mut row = Object::new();
        row.insert("id", json!(format!("attribute-{index}")));
        row.insert("key", json!(attribute.key.as_str()));
        row.insert("value", json!(attribute.value.as_str()));
        if let Some(definition) = &attribute.definition {
            row.insert("definition", json!(definition.as_str()));
        }
        Value::Object(row)
    }).collect();
    let authors: Vec<Value> = definition.authors.iter().map(|author| {
        let mut row = Object::new();
        row.insert("id", json!(author.id.as_str()));
        row.insert("name", json!(author.name.as_str()));
        if let Some(email) = &author.email {
            row.insert("email", json!(email.as_str()));
        }
        Value::Object(row)
    }).collect();
    let mut node_kind = Object::new();
    node_kind.insert("id", json!(identity.id.as_str()));
    node_kind.insert("name", json!(identity.name.as_str()));
    node_kind.insert("label", json!(identity.label.as_str()));
    node_kind.insert("description", json!(identity.description.as_str()));
    if let Some(unit) = &identity.unit {
        node_kind.insert("unit", json!(unit.as_str()));
    }
    if let Some(variant) = &identity.variant {
        node_kind.insert("variant", json!(variant.as_str()));
    }
    node_kind.insert("presentation", Value::Object(presentation));
    node_kind.insert("attributes", Value::Array(attributes));
    node_kind.insert("authors", Value::Array(authors));
    let kind_compatibility: Vec<Value> = definition.compatibility.iter().map(|rule| semio_framework_pack_json::json!({ "catalogId": identity.id.as_str(), "bidirectional": rule.bidirectional, "id": rule.id.as_str(), "important": false, "specificity": "handle", "source": rule.source.as_str(), "target": rule.target.as_str() })).collect();
    semio_framework_pack_json::json!({
        "schema": "manifest",
        "blockCatalog": true,
        "id": definition.node_kind.id.as_str(),
        "name": definition.node_kind.name.as_str(),
        "axes": { "portModel": "ported", "directedness": "directed" },
        "portKinds": port_kinds,
        "wireKinds": Vec::<Value>::new(),
        "edgeKinds": Vec::<Value>::new(),
        "nodeKinds": [Value::Object(node_kind)],
        "kindCompatibility": kind_compatibility,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_plugin_block::BlockCompatibilityRule;
    use semio_s_artifact_block_2d_model::Block2dHandleKind;

    #[test]
    fn manifest_marks_the_catalog_and_owns_each_compatibility_rule() {
        let mut block = Block2dSnapshot::default();
        block.node_kind.id = "cell".into();
        let empty = puzzle2d_manifest_fragment(&block);
        assert_eq!(empty["blockCatalog"].as_bool(), Some(true));
        assert_eq!(empty["id"].as_str(), Some("cell"));
        assert!(empty["kindCompatibility"].as_array().unwrap().is_empty());
        block.compatibility.push(BlockCompatibilityRule { id: "rule".into(), source: "h".into(), target: "h".into(), bidirectional: true });
        block.handle_kinds.push(Block2dHandleKind { id: "h".into(), name: String::new(), label: String::new(), color: String::new(), default_wire_kind: String::new() });
        let wire = puzzle2d_manifest_fragment(&block);
        assert_eq!(wire["portKinds"][0]["catalogId"].as_str(), Some("cell"));
        assert_eq!(wire["kindCompatibility"][0]["catalogId"].as_str(), Some("cell"));
    }
}
