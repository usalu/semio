//! 🧪️ Jack document ↔ exchange round trips, checked against quick-xml.

use super::*;

fn property(value: &serde_json::Value) -> PropertyValue {
    match value {
        serde_json::Value::Null => PropertyValue::Null,
        serde_json::Value::Bool(value) => PropertyValue::Bool(*value),
        serde_json::Value::Number(value) => PropertyValue::Number(value.as_f64().expect("number")),
        serde_json::Value::String(value) => PropertyValue::String(value.clone()),
        serde_json::Value::Array(values) => PropertyValue::Array(values.iter().map(property).collect()),
        serde_json::Value::Object(values) => PropertyValue::Object(values.iter().map(|(key, value)| (key.clone(), property(value))).collect()),
    }
}

fn bag(value: &serde_json::Value) -> PropertyBag {
    value.as_object().expect("object").iter().map(|(key, value)| (key.clone(), property(value))).collect()
}

fn text(value: &serde_json::Value) -> String {
    value.as_str().expect("text").to_string()
}

fn number(value: &serde_json::Value) -> f64 {
    value.as_f64().expect("number")
}

fn items<'a>(value: &'a serde_json::Value, key: &str) -> &'a [serde_json::Value] {
    value[key].as_array().expect("array")
}

fn document() -> JackDocument {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("fixture");
    let port = |port: &serde_json::Value| Port { id: text(&port["id"]), kind: text(&port["kind"]), direction: if port["direction"] == "in" { PortDirection::In } else { PortDirection::Out }, properties: bag(&port["properties"]) };
    let nodes: Vec<Node> = items(&fixture, "nodes")
        .iter()
        .map(|node| Node { id: text(&node["id"]), kind: text(&node["kind"]), name: text(&node["name"]), x: number(&node["x"]), y: number(&node["y"]), width: number(&node["width"]), height: number(&node["height"]), ports: items(node, "ports").iter().map(port).collect(), properties: bag(&node["properties"]) })
        .collect();
    let edges: Vec<Edge> = items(&fixture, "edges").iter().map(|edge| Edge { id: text(&edge["id"]), kind: text(&edge["kind"]), source: text(&edge["source"]), target: text(&edge["target"]), properties: bag(&edge["properties"]) }).collect();
    let snapshot = JackSnapshot {
        schema: TRINITY_GRAPH_SCHEMA.into(),
        name: text(&fixture["name"]),
        manifest_id: TRINITY_JACK_DEFAULT_MANIFEST_ID.into(),
        camera: Camera::default(),
        content: jack_content_handle(&jack_content_snapshot_from_working(&nodes, &edges)),
        root_node_id: Some("core".into()),
        query: text(&fixture["query"]),
    };
    JackDocument { snapshot, nodes, edges }
}

#[test]
fn every_importable_format_restores_the_document() {
    let document = document();
    for format in [GraphFormat::Json, GraphFormat::Txt, GraphFormat::GraphMl] {
        let exported = export_document(&document, format).expect("export");
        let imported = import_document(&exported.bytes, format).expect("import");
        assert_eq!(imported.document, document, "{format:?}");
    }
}

#[test]
fn a_third_party_reader_sees_every_node_and_edge() {
    let exported = export_document(&document(), GraphFormat::GraphMl).expect("export");
    let mut reader = quick_xml::Reader::from_reader(exported.bytes.as_slice());
    let (mut buffer, mut nodes, mut edges) = (Vec::new(), 0, 0);
    loop {
        match reader.read_event_into(&mut buffer).expect("well-formed GraphML") {
            quick_xml::events::Event::Start(element) | quick_xml::events::Event::Empty(element) => match element.local_name().as_ref() {
                name if AsRef::<[u8]>::as_ref(name) == b"node" => nodes += 1,
                name if AsRef::<[u8]>::as_ref(name) == b"edge" => edges += 1,
                _ => {}
            },
            quick_xml::events::Event::Eof => break,
            _ => {}
        }
        buffer.clear();
    }
    assert_eq!((nodes, edges), (2, 1));
}

#[test]
fn the_fixture_draws_and_tabulates() {
    for format in [GraphFormat::NodesCsv, GraphFormat::EdgesCsv, GraphFormat::Xlsx, GraphFormat::Svg, GraphFormat::Pdf, GraphFormat::Png] {
        assert!(!export_document(&document(), format).expect("export").bytes.is_empty(), "{format:?}");
    }
}
