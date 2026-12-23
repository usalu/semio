//! 🔀️ The flow document as a neutral graph: widgets are nodes with their fields as typed properties, synapses are edges between ports.

extern crate semio_framework_value_derive as value_derive;

pub use semio_s_artifact_stdio_exchange_graph::{export, import, Exported, GraphError, GraphExchange, GraphFormat, Language, Notice};

use semio_framework_artifact_flow_flow::retained::{FlowOwner, FlowRetirement};
use semio_framework_artifact_flow_flow::{OrderedMap, SynapseSpec, Widget, WidgetLayout};
use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_s_artifact_flow_flow_schema::{flow_content_child_handle_and_cache, flow_content_snapshot_from_working, flow_working_scene, is_annotation_node, working_from_flow_content_snapshot, FlowSnapshot, FLOW_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_exchange_graph::{dsl_value_of, semio_value_of, GraphEdgeId, GraphNodeId, SemioGraphEdge, SemioGraphNode, SemioGraphPort, SemioGraphPortKind, SemioGraphSnapshot, SemioPoint2, SemioValue, SemioValueEntry};
use semio_s_artifact_stdio_semio_flow::schema::snapshot::{FlowNode, SemioFlowSnapshot};
use std::collections::BTreeSet;

/// 🏷️ The artifact kind a flow graph exchange names.
pub const FLOW_ARTIFACT_KIND: &str = "s.flow.flow";

const SCHEMA: &str = "flow.schema";
const ANNOTATIONS: &str = "flow.annotations";
const ORPHAN_LAYOUT: &str = "flow.layoutWithoutWidget";
const DANGLING: &str = "flow.danglingSynapses";
const UNPLACED: &str = "semio.unplaced";

/// 📄️ Everything a flow document persists: its widgets, synapses, placements and canvas annotations.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
#[value(rename_all = "camelCase")]
pub struct FlowGraphDocument {
    pub schema: String,
    #[value(default)]
    pub widgets: Vec<Widget>,
    #[value(default)]
    pub synapses: Vec<SynapseSpec>,
    #[value(default)]
    pub layout: OrderedMap<WidgetLayout>,
    #[value(default)]
    pub annotations: Vec<FlowNode>,
}

impl FlowGraphDocument {
    /// 📭️ A document with no content.
    pub fn empty() -> Self {
        Self { schema: FLOW_DOCUMENT_SCHEMA.into(), widgets: Vec::new(), synapses: Vec::new(), layout: OrderedMap::new(), annotations: Vec::new() }
    }

    /// 🪆️ The document whose content child is `content`.
    pub fn from_content(schema: &str, content: &SemioFlowSnapshot) -> Self {
        let (widgets, synapses, layout) = working_from_flow_content_snapshot(content);
        let annotations = content.nodes.iter().filter(|node| is_annotation_node(node)).cloned().collect();
        Self { schema: schema.into(), widgets, synapses, layout, annotations }
    }

    /// 🗜️ The content child of this document.
    pub fn to_content(&self) -> SemioFlowSnapshot {
        let mut content = flow_content_snapshot_from_working(&self.widgets, &self.synapses, &self.layout);
        content.nodes.extend(self.annotations.iter().cloned());
        content
    }

    /// 🧊️ Closes the retained maps the widgets and placements own.
    pub fn retire_cold(self) {
        for widget in self.widgets {
            widget.retire_cold();
        }
        FlowRetirement::from_owner(FlowOwner::Layouts(self.layout)).retire_cold();
    }
}

/// 📥️ A read document and what could not be used.
#[derive(Debug)]
pub struct FlowImport {
    pub document: FlowGraphDocument,
    pub notices: Vec<Notice>,
}

fn entry(key: &str, value: SemioValue) -> SemioValueEntry {
    SemioValueEntry { key: key.into(), value }
}

fn widget_fields(widget: &Widget) -> Vec<(String, DslValue)> {
    match widget.to_value() {
        DslValue::Object(fields) => fields.into_iter().filter(|(key, _)| key != "kind" && key != "id").collect(),
        _ => Vec::new(),
    }
}

fn widget_label(widget: &Widget) -> String {
    match widget {
        Widget::InputSlider { label, .. } => label.clone(),
        Widget::Variable { name, .. } => name.clone(),
        Widget::Cluster { name, .. } if !name.is_empty() => name.clone(),
        Widget::Neuron { neuron_kind, .. } => neuron_kind.clone(),
        other => semio_s_artifact_flow_flow_schema::standards::v1::subsets::any::schema::widget_kind_label(other).into(),
    }
}

fn node_ports(widget: &Widget, id: &str, synapses: &[SynapseSpec]) -> Vec<SemioGraphPort> {
    let mut ports: Vec<(String, bool, bool)> = Vec::new();
    let mut add = |name: &str, input: bool| {
        if name.is_empty() {
            return;
        }
        let index = ports.iter().position(|port| port.0 == name).unwrap_or_else(|| {
            ports.push((name.to_string(), false, false));
            ports.len() - 1
        });
        if input {
            ports[index].1 = true;
        } else {
            ports[index].2 = true;
        }
    };
    if let Widget::Neuron { input_ports, output_ports, .. } = widget {
        input_ports.iter().for_each(|name| add(name, true));
        output_ports.iter().for_each(|name| add(name, false));
    }
    for synapse in synapses {
        if synapse.to == id {
            add(&synapse.to_port, true);
        }
        if synapse.from == id {
            add(&synapse.from_port, false);
        }
    }
    ports
        .into_iter()
        .map(|(name, input, output)| {
            let kind = match (input, output) {
                (true, true) => SemioGraphPortKind::InOut,
                (false, _) => SemioGraphPortKind::Out,
                (true, false) => SemioGraphPortKind::In,
            };
            SemioGraphPort { name, kind, category: String::new(), properties: Vec::new() }
        })
        .collect()
}

/// 🕸️ The document as one graph; [`from_exchange`] reads it back unchanged.
pub fn to_exchange(document: &FlowGraphDocument) -> GraphExchange {
    let widget_id = semio_s_artifact_flow_flow_schema::standards::v1::subsets::any::schema::widget_id;
    let ids: BTreeSet<&str> = document.widgets.iter().map(widget_id).collect();
    let nodes = document
        .widgets
        .iter()
        .map(|widget| {
            let id = widget_id(widget);
            let mut properties: Vec<SemioValueEntry> = widget_fields(widget).into_iter().map(|(key, value)| entry(&key, semio_value_of(&value))).collect();
            let position = match document.layout.get(id) {
                Some(layout) => SemioPoint2 { x: layout.x, y: layout.y },
                None => {
                    properties.push(entry(UNPLACED, SemioValue::Bool { value: true }));
                    SemioPoint2::default()
                }
            };
            SemioGraphNode {
                id: GraphNodeId::new(id),
                kind: semio_s_artifact_flow_flow_schema::standards::v1::subsets::any::schema::widget_kind_label(widget).into(),
                label: widget_label(widget),
                position,
                width: 0.0,
                height: 0.0,
                ports: node_ports(widget, id, &document.synapses),
                properties,
            }
        })
        .collect();
    let mut edges = Vec::new();
    let mut dangling = Vec::new();
    for (index, synapse) in document.synapses.iter().enumerate() {
        if !ids.contains(synapse.from.as_str()) || !ids.contains(synapse.to.as_str()) {
            dangling.push(semio_value_of(&DslValue::object([("index".to_string(), DslValue::uint(index as u64)), ("synapse".to_string(), synapse.to_value())])));
            continue;
        }
        let port = |name: &str| (!name.is_empty()).then(|| name.to_string());
        edges.push(SemioGraphEdge {
            id: GraphEdgeId::new(&synapse.id),
            source: GraphNodeId::new(&synapse.from),
            target: GraphNodeId::new(&synapse.to),
            kind: "data".into(),
            label: String::new(),
            source_port: port(&synapse.from_port),
            target_port: port(&synapse.to_port),
            properties: Vec::new(),
        });
    }
    let mut exchange = GraphExchange::new(FLOW_ARTIFACT_KIND, SemioGraphSnapshot { nodes, edges, ..Default::default() });
    exchange.set_attribute(SCHEMA, SemioValue::Str { value: document.schema.clone() });
    if !document.annotations.is_empty() {
        exchange.set_attribute(ANNOTATIONS, SemioValue::List { items: document.annotations.iter().map(|node| semio_value_of(&node.to_value())).collect() });
    }
    let orphans: Vec<(String, DslValue)> = document.layout.iter().filter(|(id, _)| !ids.contains(id.as_str())).map(|(id, layout)| (id.clone(), layout.to_value())).collect();
    if !orphans.is_empty() {
        exchange.set_attribute(ORPHAN_LAYOUT, semio_value_of(&DslValue::Object(orphans.into_iter().collect())));
    }
    if !dangling.is_empty() {
        exchange.set_attribute(DANGLING, SemioValue::List { items: dangling });
    }
    exchange
}

fn read<T: FromValue>(value: DslValue, what: &str) -> Result<T, GraphError> {
    T::from_value(value).map_err(|error| GraphError::new(format!("{what}: {error:?}")))
}

fn read_widget(kind: &str, id: &str, fields: &[(String, DslValue)]) -> Result<Widget, GraphError> {
    let mut object = vec![("kind".to_string(), DslValue::String(kind.into())), ("id".to_string(), DslValue::String(id.into()))];
    object.extend(fields.iter().cloned());
    read(DslValue::object(object), &format!("node {id:?}"))
}

fn foreign_fields(node: &SemioGraphNode, fields: &mut Vec<(String, DslValue)>) {
    let mut fill = |key: &str, value: DslValue| {
        if fields.iter().all(|(known, _)| known != key) {
            fields.push((key.to_string(), value));
        }
    };
    let names = |wanted: SemioGraphPortKind| DslValue::Array(node.ports.iter().filter(|port| port.kind == wanted || port.kind == SemioGraphPortKind::InOut).map(|port| DslValue::String(port.name.clone())).collect());
    match node.kind.as_str() {
        "inputSlider" => fill("label", DslValue::String(node.label.clone())),
        "neuron" if !node.ports.is_empty() => {
            fill("inputPorts", names(SemioGraphPortKind::In));
            fill("outputPorts", names(SemioGraphPortKind::Out));
        }
        _ => {}
    }
}

fn push_notice(notices: &mut Vec<Notice>, count: usize, code: &'static str, english: &str, german: &str) {
    if count > 0 {
        notices.push(Notice::new(code, format!("{count} {english}"), format!("{count} {german}")));
    }
}

fn fill_document(exchange: &GraphExchange, document: &mut FlowGraphDocument, notices: &mut Vec<Notice>) -> Result<(), GraphError> {
    let semio = exchange.kind == FLOW_ARTIFACT_KIND && exchange.attribute(SCHEMA).is_some();
    let (mut unknown, mut dropped_fields, mut dropped_sizes, mut dropped_edge_data, mut unplaced) = (BTreeSet::new(), 0usize, 0usize, 0usize, 0usize);
    let mut unknown_nodes = 0usize;
    for node in &exchange.graph.nodes {
        let id = node.id.value.as_str();
        let mut fields: Vec<(String, DslValue)> = node.properties.iter().filter(|property| property.key != UNPLACED).map(|property| (property.key.clone(), dsl_value_of(&property.value))).collect();
        if !semio {
            foreign_fields(node, &mut fields);
        }
        let widget = match read_widget(&node.kind, id, &fields) {
            Ok(widget) => {
                let held = widget_fields(&widget);
                dropped_fields += fields.iter().filter(|(key, _)| held.iter().all(|(known, _)| known != key)).count();
                widget
            }
            Err(error) if semio => return Err(error),
            Err(_) => {
                unknown.insert(node.kind.clone());
                unknown_nodes += 1;
                dropped_fields += node.properties.len();
                Widget::InputNote { id: id.into(), text: if node.label.is_empty() { id.into() } else { node.label.clone() } }
            }
        };
        document.widgets.push(widget);
        let placed = if semio { node.properties.iter().all(|property| property.key != UNPLACED) } else { node.position != SemioPoint2::default() };
        if placed {
            document.layout.insert(id.into(), WidgetLayout { x: node.position.x, y: node.position.y });
        } else if !semio {
            unplaced += 1;
        }
        if !semio && (node.width != 0.0 || node.height != 0.0) {
            dropped_sizes += 1;
        }
    }
    for edge in &exchange.graph.edges {
        if !semio && (!edge.properties.is_empty() || !edge.label.is_empty() || !matches!(edge.kind.as_str(), "" | "data")) {
            dropped_edge_data += 1;
        }
        document.synapses.push(SynapseSpec {
            id: edge.id.value.clone(),
            from: edge.source.value.clone(),
            to: edge.target.value.clone(),
            from_port: edge.source_port.clone().unwrap_or_default(),
            to_port: edge.target_port.clone().unwrap_or_default(),
        });
    }
    let mut dropped_attributes = 0usize;
    for attribute in &exchange.attributes {
        let value = dsl_value_of(&attribute.value);
        match (attribute.key.as_str(), semio) {
            (SCHEMA, true) => document.schema = read(value, SCHEMA)?,
            (ANNOTATIONS, true) => document.annotations = read(value, ANNOTATIONS)?,
            (ORPHAN_LAYOUT, true) => {
                let DslValue::Object(entries) = value else { return Err(GraphError::new(format!("{ORPHAN_LAYOUT} is not an object"))) };
                for (id, layout) in entries {
                    let layout = read(layout, ORPHAN_LAYOUT)?;
                    document.layout.insert(id, layout);
                }
            }
            (DANGLING, true) => {
                let DslValue::Array(items) = value else { return Err(GraphError::new(format!("{DANGLING} is not a list"))) };
                for item in items {
                    let index = item.get("index").and_then(DslValue::as_u64).ok_or_else(|| GraphError::new(format!("{DANGLING} has no index")))?;
                    let synapse = read(item.get("synapse").cloned().unwrap_or(DslValue::Null), DANGLING)?;
                    document.synapses.insert((index as usize).min(document.synapses.len()), synapse);
                }
            }
            _ => dropped_attributes += 1,
        }
    }
    if unknown_nodes > 0 {
        let kinds = unknown.into_iter().map(|kind| format!("{kind:?}")).collect::<Vec<_>>().join(", ");
        notices.push(Notice::new("flow.unknown-node-kind", format!("{unknown_nodes} node(s) of unknown or incomplete kind ({kinds}) became notes"), format!("{unknown_nodes} Knoten unbekannter oder unvollständiger Art ({kinds}) wurden zu Notizen")));
    }
    push_notice(notices, dropped_fields, "flow.node-property-dropped", "node propertie(s) no widget holds were dropped", "Knoteneigenschaften, die kein Widget hält, wurden verworfen");
    push_notice(notices, dropped_sizes, "flow.node-size-dropped", "node size(s) were dropped", "Knotengrößen wurden verworfen");
    push_notice(notices, dropped_edge_data, "flow.edge-data-dropped", "edge(s) lost their label, kind or properties", "Kanten haben Beschriftung, Art oder Eigenschaften verloren");
    push_notice(notices, dropped_attributes, "flow.graph-attribute-dropped", "graph attribute(s) were dropped", "Graphattribute wurden verworfen");
    push_notice(notices, unplaced, "flow.node-unplaced", "node(s) have no position; use Reorganize to lay them out", "Knoten haben keine Position; mit Neu anordnen verteilen");
    Ok(())
}

/// 📥️ The document a graph holds. A graph another tool wrote is read as far as widgets and synapses reach, with a notice for what was not.
pub fn from_exchange(exchange: &GraphExchange) -> Result<FlowImport, GraphError> {
    exchange.validate()?;
    let mut document = FlowGraphDocument::empty();
    let mut notices = Vec::new();
    match fill_document(exchange, &mut document, &mut notices) {
        Ok(()) => Ok(FlowImport { document, notices }),
        Err(error) => {
            document.retire_cold();
            Err(error)
        }
    }
}

/// 📤️ One document in one graph format.
pub fn export_document(document: &FlowGraphDocument, format: GraphFormat) -> Result<Exported, GraphError> {
    export(&to_exchange(document), format)
}

/// 📥️ The document a file of an importable graph format holds.
pub fn import_document(bytes: &[u8], format: GraphFormat) -> Result<FlowImport, GraphError> {
    let imported = import(bytes, format)?;
    let mut read = from_exchange(&imported.exchange)?;
    read.notices.splice(0..0, imported.notices);
    Ok(read)
}

/// 📤️ The composed document of a parent snapshot in one graph format; annotations live only in the content child and are not part of it.
pub fn export_snapshot(snapshot: &FlowSnapshot, format: GraphFormat) -> Result<Exported, GraphError> {
    let (widgets, synapses, layout) = flow_working_scene(snapshot).into_parts();
    let document = FlowGraphDocument { schema: snapshot.schema.clone(), widgets, synapses, layout, annotations: Vec::new() };
    let exported = export_document(&document, format);
    document.retire_cold();
    exported
}

/// 📥️ The parent snapshot a graph file composes; canvas annotations are reported as dropped.
pub fn import_snapshot(bytes: &[u8], format: GraphFormat) -> Result<(FlowSnapshot, Vec<Notice>), GraphError> {
    let FlowImport { document, mut notices } = import_document(bytes, format)?;
    let FlowGraphDocument { schema, widgets, synapses, layout, annotations } = document;
    push_notice(&mut notices, annotations.len(), "flow.annotation-dropped", "canvas annotation(s) were dropped", "Zeichenflächen-Anmerkungen wurden verworfen");
    Ok((FlowSnapshot { schema, content: flow_content_child_handle_and_cache(widgets, synapses, layout) }, notices))
}

#[path = "../📥️import/🧩️deserializers/🗿️artifacts/📰️xml/🔖️1.0/✳️any/🦀️.rs"]
pub mod import_xml;
#[path = "../📤️export/🧵️serializers/🗿️artifacts/📰️xml/🔖️1.0/✳️any/🦀️.rs"]
pub mod export_xml;
#[path = "../📤️export/🧵️serializers/🗿️artifacts/📊️csv/🔖️rfc4180/✳️any/🦀️.rs"]
pub mod export_csv;
#[path = "../📤️export/🧵️serializers/🗿️artifacts/📕️xlsx/🔖️ecma-376/✳️any/🦀️.rs"]
pub mod export_xlsx;
#[path = "../📤️export/🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs"]
pub mod export_svg;
#[path = "../📤️export/🧵️serializers/🗿️artifacts/📖️pdf/7️⃣1.7/✳️any/🦀️.rs"]
pub mod export_pdf;
#[path = "../📤️export/🧵️serializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🦀️.rs"]
pub mod export_png;

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
