//! 🔀️ The one Jack document ↔ neutral graph mapping every import and export leaf goes through.

use crate::standards::v1::subsets::any::schema::content::{jack_working_scene_from_read, JackContentChild};
use crate::standards::v1::subsets::any::schema::content_read::JackContentProjection;
use crate::standards::v1::subsets::any::schema::graph::{Camera, Edge, Node, Port, TRINITY_GRAPH_SCHEMA, TRINITY_JACK_DEFAULT_MANIFEST_ID, TRINITY_JACK_DEFAULT_QUERY};
use crate::standards::v1::subsets::any::schema::snapshot::JackSnapshot;
use semio_framework_graph_manifest::{PortDirection, PropertyBag, PropertyValue};
use semio_framework_value::{DslValue, FromValue, ToValue, ValueError, ValueRefusalKind};
use semio_s_artifact_stdio_exchange_graph as graph;
use semio_s_artifact_stdio_semio_base::schema::geometry::{binary64_lexeme, read_binary64_lexeme};
use semio_s_artifact_stdio_semio_graph_snapshot::schema::snapshot::STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA;

pub use graph::{dsl_value_of, semio_value_of, Exported, GraphEdgeId, GraphError, GraphExchange, GraphFormat, GraphNodeId, Language, Notice, SemioGraphEdge, SemioGraphNode, SemioGraphPort, SemioGraphPortKind, SemioGraphSnapshot, SemioPoint2, SemioValue, SemioValueEntry};

pub const JACK_EXCHANGE_KIND: &str = "s.trinity.jack";
const ENTITY_MAXIMUM: usize = 16_384;
const MEMBER_MAXIMUM: usize = 128;
const EXACT_INTEGER_MAXIMUM: i64 = 1 << 53;
pub const JACK_IMPORT_STDIO_KINDS: &[&str] = &["stdio.json", "stdio.txt", "stdio.xml"];
pub const JACK_EXPORT_STDIO_KINDS: &[&str] = &["stdio.json", "stdio.txt", "stdio.xml", "stdio.csv", "stdio.xlsx", "stdio.svg", "stdio.pdf", "stdio.png"];

/// 📥️ [`JACK_IMPORT_STDIO_KINDS`] as owned kind ids.
pub fn import_stdio_kinds() -> Vec<String> {
    JACK_IMPORT_STDIO_KINDS.iter().map(|kind| kind.to_string()).collect()
}

/// 📤️ [`JACK_EXPORT_STDIO_KINDS`] as owned kind ids.
pub fn export_stdio_kinds() -> Vec<String> {
    JACK_EXPORT_STDIO_KINDS.iter().map(|kind| kind.to_string()).collect()
}

/// 🗿️ A Jack document with its composed graph: the parent snapshot and the child's nodes and edges.
#[derive(Clone, Debug, PartialEq)]
pub struct JackDocument {
    pub snapshot: JackSnapshot,
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
}

impl JackDocument {
    /// 🔎️ The document read through the exact published child.
    pub fn read(snapshot: &JackSnapshot, content: &dyn JackContentProjection) -> Result<Self, ValueError> {
        let scene = jack_working_scene_from_read(content)?;
        Ok(Self { snapshot: snapshot.clone(), nodes: scene.nodes, edges: scene.edges })
    }
}

/// 📥️ A read document and everything that could not be kept.
#[derive(Clone, Debug, PartialEq)]
pub struct JackImport {
    pub document: JackDocument,
    pub notices: Vec<Notice>,
}

//#region 🔖️GraphMapping
pub fn property_to_semio(value: &PropertyValue) -> SemioValue {
    match value {
        PropertyValue::Null => SemioValue::Null,
        PropertyValue::Bool(value) => SemioValue::Bool { value: *value },
        PropertyValue::Number(value) => SemioValue::Float { lexeme: binary64_lexeme(*value) },
        PropertyValue::Integer(lexeme) => SemioValue::Int { lexeme: lexeme.clone() },
        PropertyValue::String(value) => SemioValue::Str { value: value.clone() },
        PropertyValue::Bytes(value) => SemioValue::Bytes { value: value.clone() },
        PropertyValue::Ref(value) => SemioValue::Ref { id: graph::ValueId::new(value.clone()) },
        PropertyValue::Array(values) => SemioValue::List { items: values.iter().map(property_to_semio).collect() },
        PropertyValue::Object(values) => SemioValue::Map { entries: properties_to_semio(values) },
    }
}

pub fn properties_to_semio(values: &PropertyBag) -> Vec<SemioValueEntry> {
    values.iter().map(|(key, value)| SemioValueEntry { key: key.clone(), value: property_to_semio(value) }).collect()
}

fn property_from_semio(value: &SemioValue) -> Result<PropertyValue, ValueError> {
    Ok(match value {
        SemioValue::Null => PropertyValue::Null,
        SemioValue::Bool { value } => PropertyValue::Bool(*value),
        SemioValue::Float { lexeme } => PropertyValue::Number(read_binary64_lexeme(lexeme)?),
        SemioValue::Str { value } => PropertyValue::String(value.clone()),
        SemioValue::List { items } => PropertyValue::Array(items.iter().map(property_from_semio).collect::<Result<_, _>>()?),
        SemioValue::Map { entries } => PropertyValue::Object(properties_from_semio(entries)?),
        SemioValue::Int { lexeme } => PropertyValue::Integer(lexeme.clone()),
        SemioValue::Bytes { value } => PropertyValue::Bytes(value.clone()),
        SemioValue::Ref { id } => PropertyValue::Ref(id.value.clone()),
    })
}

fn properties_from_semio(values: &[SemioValueEntry]) -> Result<PropertyBag, ValueError> {
    let mut result = PropertyBag::new();
    for entry in values {
        if result.contains_key(&entry.key) {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Jack query projection requires unique property keys"));
        }
        result.insert(entry.key.clone(), property_from_semio(&entry.value)?);
    }
    Ok(result)
}

pub fn validate_endpoint(node: &str, port: Option<&str>) -> Result<(), ValueError> {
    if node.is_empty() || node.contains('@') || port.is_some_and(str::is_empty) {
        return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Jack query endpoint requires a nonempty node without a separator and a nonempty port when specified"));
    }
    Ok(())
}

fn endpoint(node: &str, port: Option<&str>) -> Result<String, ValueError> {
    validate_endpoint(node, port)?;
    Ok(match port {
        Some(port) => format!("{node}@{port}"),
        None => node.to_string(),
    })
}

/// 🔌️ Splits a `node@port` endpoint into the graph's node and port fields.
pub fn split_endpoint(endpoint: &str) -> (GraphNodeId, Option<String>) {
    endpoint.split_once('@').map_or((GraphNodeId::new(endpoint), None), |(node, port)| (GraphNodeId::new(node), Some(port.to_string())))
}

fn content_node(node: &Node) -> SemioGraphNode {
    SemioGraphNode {
        id: GraphNodeId::new(node.id.clone()),
        kind: node.kind.clone(),
        label: node.name.clone(),
        position: SemioPoint2 { x: node.x, y: node.y },
        width: node.width,
        height: node.height,
        ports: node
            .ports
            .iter()
            .map(|port| SemioGraphPort {
                name: port.id.clone(),
                kind: match port.direction {
                    PortDirection::In => SemioGraphPortKind::In,
                    PortDirection::Out => SemioGraphPortKind::Out,
                },
                category: port.kind.clone(),
                properties: properties_to_semio(&port.properties),
            })
            .collect(),
        properties: properties_to_semio(&node.properties),
    }
}

fn content_edge(edge: &Edge) -> SemioGraphEdge {
    let (source, source_port) = split_endpoint(&edge.source);
    let (target, target_port) = split_endpoint(&edge.target);
    SemioGraphEdge { id: GraphEdgeId::new(edge.id.clone()), source, target, kind: edge.kind.clone(), label: String::new(), source_port, target_port, properties: properties_to_semio(&edge.properties) }
}

pub fn jack_content_snapshot_from_working(nodes: &[Node], edges: &[Edge]) -> SemioGraphSnapshot {
    SemioGraphSnapshot { schema: STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA.into(), nodes: nodes.iter().map(content_node).collect(), edges: edges.iter().map(content_edge).collect() }
}

pub fn working_from_jack_content_snapshot(content: &SemioGraphSnapshot) -> Result<(Vec<Node>, Vec<Edge>), ValueError> {
    let nodes = content.nodes.iter().map(jack_node_from_content).collect::<Result<_, ValueError>>()?;
    let edges = content.edges.iter().map(jack_edge_from_content).collect::<Result<_, ValueError>>()?;
    Ok((nodes, edges))
}

/// 🔎️ Projects one declared query node from the sole retained Semio child.
pub fn jack_node_from_content(node: &SemioGraphNode) -> Result<Node, ValueError> {
    let ports = node
        .ports
        .iter()
        .map(|port| {
            Ok(Port {
                id: port.name.clone(),
                kind: port.category.clone(),
                direction: match port.kind {
                    SemioGraphPortKind::In => PortDirection::In,
                    SemioGraphPortKind::Out => PortDirection::Out,
                    SemioGraphPortKind::InOut => return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Jack query projection requires a single port direction")),
                },
                properties: properties_from_semio(&port.properties)?,
            })
        })
        .collect::<Result<_, ValueError>>()?;
    Ok(Node { id: node.id.value.clone(), kind: node.kind.clone(), name: node.label.clone(), x: node.position.x, y: node.position.y, width: node.width, height: node.height, ports, properties: properties_from_semio(&node.properties)? })
}

/// 🔗️ Projects one representable query edge without copying the retained child graph.
pub fn jack_edge_from_content(edge: &SemioGraphEdge) -> Result<Edge, ValueError> {
    if !edge.label.is_empty() {
        return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Jack query projection cannot represent an intrinsic edge label"));
    }
    Ok(Edge { id: edge.id.value.clone(), kind: edge.kind.clone(), source: endpoint(&edge.source.value, edge.source_port.as_deref())?, target: endpoint(&edge.target.value, edge.target_port.as_deref())?, properties: properties_from_semio(&edge.properties)? })
}

pub fn jack_content_handle(snapshot: &SemioGraphSnapshot) -> JackContentChild {
    use pack::snapshot::ArtifactPack;
    let bytes = SemioGraphSnapshot::encode_pack(snapshot);
    let child_id = store::content_id("jack-content", &bytes);
    let target = semio_framework_artifact_reference::ArtifactRef { artifact_id: child_id.clone(), dialect: semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.stdio.semio".into(), standard: "v1".into(), subset: "graph".into() } };
    store::os_store::artifact_child::ArtifactChild::new(child_id, target)
}
//#endregion 🔖️GraphMapping

//#region 🔖️Export
/// 📤️ Every field of the document: the graph as nodes and edges, the rest as document attributes.
pub fn to_exchange(document: &JackDocument) -> GraphExchange {
    let snapshot = &document.snapshot;
    let mut exchange = GraphExchange::new(JACK_EXCHANGE_KIND, jack_content_snapshot_from_working(&document.nodes, &document.edges));
    exchange.set_attribute("schema", SemioValue::Str { value: snapshot.schema.clone() });
    exchange.set_attribute("name", SemioValue::Str { value: snapshot.name.clone() });
    exchange.set_attribute("manifestId", SemioValue::Str { value: snapshot.manifest_id.clone() });
    exchange.set_attribute("camera", semio_value_of(&snapshot.camera.to_value()));
    exchange.set_attribute("content", semio_value_of(&snapshot.content.to_value()));
    if let Some(root) = &snapshot.root_node_id {
        exchange.set_attribute("rootNodeId", SemioValue::Str { value: root.clone() });
    }
    exchange.set_attribute("query", SemioValue::Str { value: snapshot.query.clone() });
    exchange
}

pub fn export_document(document: &JackDocument, format: GraphFormat) -> Result<Exported, GraphError> {
    graph::export(&to_exchange(document), format)
}

/// 📁️ The download name of one export.
pub fn export_file_name(snapshot: &JackSnapshot, format: GraphFormat) -> String {
    let stem: String = snapshot.name.trim().chars().map(|character| if character.is_control() || "/\\:*?\"<>|".contains(character) { '-' } else { character }).take(96).collect();
    format!("{}{}", if stem.is_empty() { "jack" } else { &stem }, format.file_suffix())
}
//#endregion 🔖️Export

//#region 🔖️Import
#[derive(Default)]
struct Losses {
    port_directions: usize,
    edge_labels: usize,
    integers: usize,
    values: usize,
    duplicates: usize,
}

impl Losses {
    fn value(&mut self, value: SemioValue) -> Option<SemioValue> {
        Some(match value {
            SemioValue::Int { lexeme } => match lexeme.parse::<i64>() {
                Ok(integer) if integer.unsigned_abs() <= EXACT_INTEGER_MAXIMUM.unsigned_abs() => SemioValue::Float { lexeme: binary64_lexeme(integer as f64) },
                _ => {
                    self.integers += 1;
                    SemioValue::Str { value: lexeme }
                }
            },
            SemioValue::Float { lexeme } if read_binary64_lexeme(&lexeme).is_err() => {
                self.values += 1;
                SemioValue::Str { value: lexeme }
            }
            SemioValue::List { items } => SemioValue::List { items: items.into_iter().filter_map(|item| self.value(item)).collect() },
            SemioValue::Map { entries } => SemioValue::Map { entries: self.properties(entries) },
            SemioValue::Bytes { .. } | SemioValue::Ref { .. } => {
                self.values += 1;
                return None;
            }
            other => other,
        })
    }

    fn properties(&mut self, properties: Vec<SemioValueEntry>) -> Vec<SemioValueEntry> {
        let mut kept: Vec<SemioValueEntry> = Vec::with_capacity(properties.len());
        for entry in properties {
            if kept.iter().any(|previous| previous.key == entry.key) {
                self.duplicates += 1;
            } else if let Some(value) = self.value(entry.value) {
                kept.push(SemioValueEntry { key: entry.key, value });
            }
        }
        kept
    }

    /// 🧹️ Brings a foreign graph into what a Jack graph holds and counts what changed.
    fn fit(&mut self, snapshot: &mut SemioGraphSnapshot) {
        for node in &mut snapshot.nodes {
            node.properties = self.properties(std::mem::take(&mut node.properties));
            for port in &mut node.ports {
                if port.kind == SemioGraphPortKind::InOut {
                    port.kind = SemioGraphPortKind::Out;
                    self.port_directions += 1;
                }
                port.properties = self.properties(std::mem::take(&mut port.properties));
            }
        }
        for edge in &mut snapshot.edges {
            let label = std::mem::take(&mut edge.label);
            if !label.is_empty() {
                self.edge_labels += 1;
                edge.properties.push(SemioValueEntry { key: "label".into(), value: SemioValue::Str { value: label } });
            }
            edge.properties = self.properties(std::mem::take(&mut edge.properties));
        }
    }

    fn notices(&self) -> Vec<Notice> {
        [
            (self.port_directions, "jack.port-direction", "two-way port(s) read as output ports", "Zwei-Wege-Anschlüsse als Ausgänge gelesen"),
            (self.edge_labels, "jack.edge-label", "edge label(s) kept as the edge property `label`", "Kantenbeschriftungen als Kanteneigenschaft `label` übernommen"),
            (self.integers, "jack.large-integer", "integer(s) too large for a Jack number kept as text", "zu große Ganzzahlen für eine Jack-Zahl als Text übernommen"),
            (self.values, "jack.value-dropped", "value(s) Jack cannot hold dropped or kept as text", "von Jack nicht darstellbare Werte verworfen oder als Text übernommen"),
            (self.duplicates, "jack.duplicate-property", "repeated property key(s) dropped", "doppelte Eigenschaftsschlüssel verworfen"),
        ]
        .into_iter()
        .filter(|(count, ..)| *count > 0)
        .map(|(count, code, english, german)| Notice::new(code, format!("{count} {english}"), format!("{count} {german}")))
        .collect()
    }
}

/// 🧮️ A square grid for a graph that carries no positions.
fn lay_out(nodes: &mut [Node]) {
    let columns = (1..).find(|columns| columns * columns >= nodes.len()).unwrap_or(1);
    for (index, node) in nodes.iter_mut().enumerate() {
        node.x = (index % columns) as f64 * 240.0;
        node.y = (index / columns) as f64 * 160.0;
    }
}

fn text_attribute(exchange: &GraphExchange, key: &str) -> Result<String, GraphError> {
    match exchange.attribute(key) {
        Some(SemioValue::Str { value }) => Ok(value.clone()),
        _ => Err(GraphError::new(format!("the Jack attribute {key:?} is missing or is not text"))),
    }
}

fn typed_attribute<T: FromValue>(exchange: &GraphExchange, key: &str) -> Result<T, GraphError> {
    let value: DslValue = exchange.attribute(key).map(dsl_value_of).ok_or_else(|| GraphError::new(format!("the Jack attribute {key:?} is missing")))?;
    T::from_value(value).map_err(|error| GraphError::new(format!("the Jack attribute {key:?}: {}", error.into_message())))
}

fn check_extent(snapshot: &SemioGraphSnapshot) -> Result<(), GraphError> {
    if snapshot.nodes.len() > ENTITY_MAXIMUM || snapshot.edges.len() > ENTITY_MAXIMUM {
        return Err(GraphError::new(format!("a Jack graph holds at most {ENTITY_MAXIMUM} nodes and {ENTITY_MAXIMUM} edges")));
    }
    if let Some(node) = snapshot.nodes.iter().find(|node| node.ports.len() > MEMBER_MAXIMUM || node.properties.len() > MEMBER_MAXIMUM) {
        return Err(GraphError::new(format!("node {:?} has more than {MEMBER_MAXIMUM} ports or properties", node.id.value)));
    }
    if let Some(edge) = snapshot.edges.iter().find(|edge| edge.properties.len() > MEMBER_MAXIMUM) {
        return Err(GraphError::new(format!("edge {:?} has more than {MEMBER_MAXIMUM} properties", edge.id.value)));
    }
    Ok(())
}

/// 📥️ A Jack graph restores every field; any other graph becomes a new document under the default manifest and query.
pub fn from_exchange(exchange: &GraphExchange) -> Result<JackImport, GraphError> {
    exchange.validate()?;
    let own = exchange.kind == JACK_EXCHANGE_KIND;
    let mut graph_snapshot = exchange.graph.clone();
    let mut losses = Losses::default();
    losses.fit(&mut graph_snapshot);
    check_extent(&graph_snapshot)?;
    let (mut nodes, edges) = working_from_jack_content_snapshot(&graph_snapshot).map_err(|error| GraphError::new(error.into_message()))?;
    let mut notices = losses.notices();
    let snapshot = if own {
        JackSnapshot {
            schema: text_attribute(exchange, "schema")?,
            name: text_attribute(exchange, "name")?,
            manifest_id: text_attribute(exchange, "manifestId")?,
            camera: typed_attribute::<Camera>(exchange, "camera")?,
            content: typed_attribute::<JackContentChild>(exchange, "content")?,
            root_node_id: exchange.attribute("rootNodeId").map(|_| text_attribute(exchange, "rootNodeId")).transpose()?,
            query: text_attribute(exchange, "query")?,
        }
    } else {
        if !exchange.attributes.is_empty() {
            let count = exchange.attributes.len();
            notices.push(Notice::new("jack.foreign-attributes", format!("{count} document attribute(s) of another graph ignored"), format!("{count} Dokumentattribute eines anderen Graphen ignoriert")));
        }
        if nodes.len() > 1 && nodes.iter().all(|node| node.x == 0.0 && node.y == 0.0) {
            lay_out(&mut nodes);
            notices.push(Notice::new("jack.laid-out", "the graph has no positions; its nodes were placed on a grid", "der Graph hat keine Positionen; die Knoten wurden in einem Raster angeordnet"));
        }
        JackSnapshot {
            schema: TRINITY_GRAPH_SCHEMA.into(),
            name: String::new(),
            manifest_id: TRINITY_JACK_DEFAULT_MANIFEST_ID.into(),
            camera: Camera::default(),
            content: jack_content_handle(&jack_content_snapshot_from_working(&nodes, &edges)),
            root_node_id: None,
            query: TRINITY_JACK_DEFAULT_QUERY.into(),
        }
    };
    snapshot.validate_schema().map_err(|error| GraphError::new(error.to_string()))?;
    Ok(JackImport { document: JackDocument { snapshot, nodes, edges }, notices })
}

/// 📥️ Reads one importable file.
pub fn import_document(bytes: &[u8], format: GraphFormat) -> Result<JackImport, GraphError> {
    let imported = graph::import(bytes, format)?;
    let mut result = from_exchange(&imported.exchange)?;
    result.notices.splice(0..0, imported.notices);
    Ok(result)
}
//#endregion 🔖️Import

//#region 🧪️Tests
//#region 🍃️Leaves
#[path = "../📤️export/🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs"]
pub mod json_export;
#[path = "../📤️export/🧵️serializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🦀️.rs"]
pub mod txt_export;
#[path = "../📤️export/🧵️serializers/🗿️artifacts/📰️xml/🔖️1.0/✳️any/🦀️.rs"]
pub mod xml_export;
#[path = "../📤️export/🧵️serializers/🗿️artifacts/📊️csv/🔖️rfc4180/✳️any/🦀️.rs"]
pub mod csv_export;
#[path = "../📤️export/🧵️serializers/🗿️artifacts/📕️xlsx/🔖️ecma-376/✳️any/🦀️.rs"]
pub mod xlsx_export;
#[path = "../📤️export/🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs"]
pub mod svg_export;
#[path = "../📤️export/🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.7/✳️any/🦀️.rs"]
pub mod pdf_export;
#[path = "../📤️export/🧵️serializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🦀️.rs"]
pub mod png_export;
#[path = "../📥️import/🧩️deserializers/🗿️artifacts/📰️xml/🔖️1.0/✳️any/🦀️.rs"]
pub mod xml_import;
#[path = "../📥️import/🧩️deserializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs"]
pub mod json_import;
#[path = "../📥️import/🧩️deserializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🦀️.rs"]
pub mod txt_import;
//#endregion 🍃️Leaves

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
