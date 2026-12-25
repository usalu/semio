//! 🕸️ GraphML 1.0 as an xml dialect over the stdio xml artifact; document attributes are `graph` data and every non-scalar value is JSON text marked `semio.type`.

use crate::{GraphEdgeId, GraphError, GraphExchange, GraphNodeId, Imported, Notice, SemioGraphEdge, SemioGraphNode, SemioGraphPort, SemioGraphPortKind, SemioGraphSnapshot, SemioPoint2, SemioValue, SemioValueEntry};
use semio_framework_pack_json::{from_json_str, to_json_string, JsonMemberPolicy};
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlDeclaration, XmlDocument, XmlNode};
use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::{xml_document_from_text, xml_document_to_text_checked};
use std::collections::{HashMap, HashSet};

const NAMESPACE: &str = "http://graphml.graphdrawing.org/xmlns";
const PREFIX: &str = "semio.";
const ESCAPED: &str = "semio.property.";
const KIND: &str = "semio.kind";
const NODE_RESERVED: [&str; 6] = ["label", "kind", "x", "y", "width", "height"];
const EDGE_RESERVED: [&str; 2] = ["label", "kind"];
const PORT_RESERVED: [&str; 2] = ["direction", "category"];

#[derive(Clone, PartialEq, Eq, Hash)]
struct Key {
    domain: &'static str,
    name: String,
    attr_type: &'static str,
    semio_type: Option<&'static str>,
}

#[derive(Default)]
struct Keys {
    order: Vec<Key>,
    ids: HashMap<Key, String>,
}

impl Keys {
    fn data(&mut self, domain: &'static str, name: &str, value: &SemioValue) -> XmlNode {
        let (attr_type, semio_type, text) = encode(value);
        let key = Key { domain, name: name.to_string(), attr_type, semio_type };
        let next = format!("d{}", self.order.len());
        let id = self.ids.entry(key.clone()).or_insert_with(|| {
            self.order.push(key);
            next
        });
        element("data", vec![attr("key", id)], if text.is_empty() { Vec::new() } else { vec![XmlNode::Text { text }] })
    }

    fn text(&mut self, domain: &'static str, name: &str, value: &str) -> XmlNode {
        self.data(domain, name, &SemioValue::Str { value: value.to_string() })
    }

    fn number(&mut self, domain: &'static str, name: &str, value: f64) -> XmlNode {
        self.data(domain, name, &SemioValue::Float { lexeme: format!("{value:?}") })
    }

    fn properties(&mut self, domain: &'static str, reserved: &[&str], properties: &[SemioValueEntry], into: &mut Vec<XmlNode>) {
        for entry in properties {
            let clashes = reserved.contains(&entry.key.as_str()) || entry.key.starts_with(PREFIX);
            let name = if clashes { format!("{ESCAPED}{}", entry.key) } else { entry.key.clone() };
            into.push(self.data(domain, &name, &entry.value));
        }
    }

    fn declarations(&self) -> Vec<XmlNode> {
        self.order
            .iter()
            .map(|key| {
                let mut attrs = vec![attr("id", &self.ids[key]), attr("for", key.domain), attr("attr.name", &key.name), attr("attr.type", key.attr_type)];
                attrs.extend(key.semio_type.map(|semio_type| attr("semio.type", semio_type)));
                element("key", attrs, Vec::new())
            })
            .collect()
    }
}

fn attr(name: &str, value: &str) -> XmlAttr {
    XmlAttr { name: name.to_string(), value: value.to_string() }
}

fn element(name: &str, attrs: Vec<XmlAttr>, children: Vec<XmlNode>) -> XmlNode {
    XmlNode::Element { name: name.to_string(), attrs, children }
}

fn line_break() -> XmlNode {
    XmlNode::Text { text: "\n".to_string() }
}

fn encode(value: &SemioValue) -> (&'static str, Option<&'static str>, String) {
    match value {
        SemioValue::Str { value } => ("string", None, value.clone()),
        SemioValue::Bool { value } => ("boolean", None, value.to_string()),
        SemioValue::Int { lexeme } if lexeme.parse::<i64>().is_ok() => ("long", None, lexeme.clone()),
        SemioValue::Int { lexeme } => ("string", Some("int"), lexeme.clone()),
        SemioValue::Float { lexeme } => ("double", None, lexeme.clone()),
        other => ("string", Some("json"), to_json_string(other)),
    }
}

fn port_direction(kind: SemioGraphPortKind) -> &'static str {
    match kind {
        SemioGraphPortKind::In => "in",
        SemioGraphPortKind::Out => "out",
        SemioGraphPortKind::InOut => "inout",
    }
}

/// ✍️ One graph as GraphML text.
pub(crate) fn write(exchange: &GraphExchange) -> Result<String, GraphError> {
    let mut keys = Keys::default();
    let mut body = vec![line_break(), keys.text("graph", KIND, &exchange.kind)];
    keys.properties("graph", &[], &exchange.attributes, &mut body);
    for node in &exchange.graph.nodes {
        let mut children = vec![keys.text("node", "kind", &node.kind), keys.text("node", "label", &node.label)];
        children.push(keys.number("node", "x", node.position.x));
        children.push(keys.number("node", "y", node.position.y));
        children.push(keys.number("node", "width", node.width));
        children.push(keys.number("node", "height", node.height));
        keys.properties("node", &NODE_RESERVED, &node.properties, &mut children);
        for port in &node.ports {
            let mut data = vec![keys.text("port", "direction", port_direction(port.kind)), keys.text("port", "category", &port.category)];
            keys.properties("port", &PORT_RESERVED, &port.properties, &mut data);
            children.push(element("port", vec![attr("name", &port.name)], data));
        }
        body.push(line_break());
        body.push(element("node", vec![attr("id", &node.id.value)], children));
    }
    for edge in &exchange.graph.edges {
        let mut attrs = vec![attr("id", &edge.id.value), attr("source", &edge.source.value), attr("target", &edge.target.value)];
        attrs.extend(edge.source_port.as_deref().map(|port| attr("sourceport", port)));
        attrs.extend(edge.target_port.as_deref().map(|port| attr("targetport", port)));
        let mut children = vec![keys.text("edge", "kind", &edge.kind), keys.text("edge", "label", &edge.label)];
        keys.properties("edge", &EDGE_RESERVED, &edge.properties, &mut children);
        body.push(line_break());
        body.push(element("edge", attrs, children));
    }
    body.push(line_break());
    let mut root = vec![line_break()];
    for declaration in keys.declarations() {
        root.push(declaration);
        root.push(line_break());
    }
    root.push(element("graph", vec![attr("id", "G"), attr("edgedefault", "directed")], body));
    root.push(line_break());
    let document = XmlDocument {
        root: Some(element("graphml", vec![attr("xmlns", NAMESPACE)], root)),
        declaration: Some(XmlDeclaration { version: "1.0".to_string(), encoding: Some("UTF-8".to_string()), ..Default::default() }),
        ..Default::default()
    };
    xml_document_to_text_checked(&document).map_err(GraphError::new)
}

struct Element<'a> {
    name: &'a str,
    attrs: &'a [XmlAttr],
    children: &'a [XmlNode],
}

impl<'a> Element<'a> {
    fn of(node: &'a XmlNode) -> Option<Self> {
        match node {
            XmlNode::Element { name, attrs, children } => Some(Self { name: name.rsplit(':').next().unwrap_or(name), attrs, children }),
            _ => None,
        }
    }

    fn attr(&self, name: &str) -> Option<&'a str> {
        self.attrs.iter().find(|attr| attr.name == name).map(|attr| attr.value.as_str())
    }

    fn elements(&self) -> impl Iterator<Item = Element<'a>> {
        self.children.iter().filter_map(Element::of)
    }

    fn text(&self) -> String {
        self.children.iter().filter_map(|child| match child {
            XmlNode::Text { text } | XmlNode::CData { text } => Some(text.as_str()),
            _ => None,
        }).collect()
    }
}

struct Declared {
    domain: String,
    name: String,
    attr_type: String,
    semio_type: Option<String>,
    default: Option<String>,
}

fn decode(declared: &Declared, text: String) -> Result<SemioValue, GraphError> {
    Ok(match (declared.semio_type.as_deref(), declared.attr_type.as_str()) {
        (Some("json"), _) => from_json_str(&text, JsonMemberPolicy::Reject).map_err(|error| GraphError::new(format!("data {:?}: {error}", declared.name)))?,
        (Some("int"), _) | (None, "int" | "long") => SemioValue::Int { lexeme: text.trim().to_string() },
        (None, "float" | "double") => SemioValue::Float { lexeme: text.trim().to_string() },
        (None, "boolean") => SemioValue::Bool { value: matches!(text.trim(), "true" | "1") },
        _ => SemioValue::Str { value: text },
    })
}

struct Reader {
    keys: Vec<(String, Declared)>,
    unknown_data: usize,
}

impl Reader {
    fn data(&mut self, element: &Element<'_>, domain: &str) -> Result<Vec<SemioValueEntry>, GraphError> {
        let mut entries = Vec::new();
        let mut present = HashSet::new();
        for data in element.elements().filter(|child| child.name == "data") {
            let key = data.attr("key").unwrap_or_default();
            let Some((_, declared)) = self.keys.iter().find(|(id, _)| id == key) else {
                self.unknown_data += 1;
                continue;
            };
            if data.elements().next().is_some() {
                self.unknown_data += 1;
                continue;
            }
            present.insert(key.to_string());
            entries.push(SemioValueEntry { key: declared.name.clone(), value: decode(declared, data.text())? });
        }
        for (id, declared) in &self.keys {
            if let Some(default) = declared.default.as_ref().filter(|_| !present.contains(id) && (declared.domain == domain || declared.domain == "all")) {
                entries.push(SemioValueEntry { key: declared.name.clone(), value: decode(declared, default.clone())? });
            }
        }
        Ok(entries)
    }
}

fn take_text(entries: &mut Vec<SemioValueEntry>, key: &str) -> String {
    match entries.iter().position(|entry| entry.key == key).map(|index| entries.remove(index).value) {
        Some(SemioValue::Str { value }) => value,
        Some(SemioValue::Int { lexeme } | SemioValue::Float { lexeme }) => lexeme,
        Some(SemioValue::Bool { value }) => value.to_string(),
        _ => String::new(),
    }
}

fn take_number(entries: &mut Vec<SemioValueEntry>, key: &str) -> f64 {
    take_text(entries, key).trim().parse().unwrap_or(0.0)
}

fn unescape(entries: Vec<SemioValueEntry>) -> Vec<SemioValueEntry> {
    entries.into_iter().map(|mut entry| {
        if let Some(key) = entry.key.strip_prefix(ESCAPED) {
            entry.key = key.to_string();
        }
        entry
    }).collect()
}

fn required<'a>(element: &Element<'a>, name: &str) -> Result<&'a str, GraphError> {
    element.attr(name).ok_or_else(|| GraphError::new(format!("a <{}> has no {name:?} attribute", element.name)))
}

/// 📖️ GraphML text as a graph; the first `graph` element is read.
pub(crate) fn read(text: &str) -> Result<Imported, GraphError> {
    let document = xml_document_from_text(text).map_err(GraphError::new)?;
    let root = document.root.as_ref().and_then(Element::of).filter(|root| root.name == "graphml").ok_or_else(|| GraphError::new("the root element is not <graphml>"))?;
    let mut reader = Reader { keys: Vec::new(), unknown_data: 0 };
    for key in root.elements().filter(|child| child.name == "key") {
        let id = required(&key, "id")?.to_string();
        let declared = Declared {
            domain: key.attr("for").unwrap_or("all").to_string(),
            name: key.attr("attr.name").unwrap_or(&id).to_string(),
            attr_type: key.attr("attr.type").unwrap_or("string").to_string(),
            semio_type: key.attr("semio.type").map(str::to_string),
            default: key.elements().find(|child| child.name == "default").map(|default| default.text()),
        };
        reader.keys.push((id, declared));
    }
    let mut graphs = root.elements().filter(|child| child.name == "graph");
    let graph = graphs.next().ok_or_else(|| GraphError::new("there is no <graph> element"))?;
    let (mut extra_graphs, mut hyperedges, mut undirected) = (graphs.count(), 0usize, 0usize);
    let mut attributes = reader.data(&graph, "graph")?;
    let kind = take_text(&mut attributes, KIND);
    let mut snapshot = SemioGraphSnapshot::default();
    let mut edges = Vec::new();
    for child in graph.elements() {
        match child.name {
            "node" => {
                extra_graphs += child.elements().filter(|inner| inner.name == "graph").count();
                let mut data = reader.data(&child, "node")?;
                let mut ports = Vec::new();
                for port in child.elements().filter(|inner| inner.name == "port") {
                    let mut port_data = reader.data(&port, "port")?;
                    let direction = match take_text(&mut port_data, "direction").as_str() {
                        "out" => SemioGraphPortKind::Out,
                        "inout" => SemioGraphPortKind::InOut,
                        _ => SemioGraphPortKind::In,
                    };
                    ports.push(SemioGraphPort { name: required(&port, "name")?.to_string(), kind: direction, category: take_text(&mut port_data, "category"), properties: unescape(port_data) });
                }
                snapshot.nodes.push(SemioGraphNode {
                    id: GraphNodeId::new(required(&child, "id")?),
                    kind: take_text(&mut data, "kind"),
                    label: take_text(&mut data, "label"),
                    position: SemioPoint2 { x: take_number(&mut data, "x"), y: take_number(&mut data, "y") },
                    width: take_number(&mut data, "width"),
                    height: take_number(&mut data, "height"),
                    ports,
                    properties: unescape(data),
                });
            }
            "edge" => edges.push(child),
            "hyperedge" => hyperedges += 1,
            _ => {}
        }
    }
    let directed_by_default = graph.attr("edgedefault") != Some("undirected");
    let mut taken: HashSet<String> = edges.iter().filter_map(|edge| edge.attr("id").map(str::to_string)).collect();
    let mut next = 0usize;
    for edge in edges {
        if !edge.attr("directed").map_or(directed_by_default, |directed| directed == "true") {
            undirected += 1;
        }
        let id = match edge.attr("id") {
            Some(id) => id.to_string(),
            None => loop {
                let id = format!("e{next}");
                next += 1;
                if taken.insert(id.clone()) {
                    break id;
                }
            },
        };
        let mut data = reader.data(&edge, "edge")?;
        snapshot.edges.push(SemioGraphEdge {
            id: GraphEdgeId::new(id),
            source: GraphNodeId::new(required(&edge, "source")?),
            target: GraphNodeId::new(required(&edge, "target")?),
            kind: take_text(&mut data, "kind"),
            label: take_text(&mut data, "label"),
            source_port: edge.attr("sourceport").map(str::to_string),
            target_port: edge.attr("targetport").map(str::to_string),
            properties: unescape(data),
        });
    }
    let mut notices = Vec::new();
    let mut note = |count: usize, code: &'static str, english: &str, german: &str| {
        if count > 0 {
            notices.push(Notice::new(code, format!("{count} {english}"), format!("{count} {german}")));
        }
    };
    note(extra_graphs, "graphml.nested-graph-dropped", "further or nested graph(s) ignored", "weitere oder verschachtelte Graphen ignoriert");
    note(hyperedges, "graphml.hyperedge-dropped", "hyperedge(s) ignored", "Hyperkanten ignoriert");
    note(undirected, "graphml.undirected-read-as-directed", "undirected edge(s) read as directed", "ungerichtete Kanten als gerichtet gelesen");
    note(reader.unknown_data, "graphml.data-dropped", "data element(s) with an undeclared key or foreign markup ignored", "Datenelemente mit unbekanntem Schlüssel oder fremdem Markup ignoriert");
    Ok(Imported { exchange: GraphExchange { kind, attributes: unescape(attributes), graph: snapshot }, notices })
}
