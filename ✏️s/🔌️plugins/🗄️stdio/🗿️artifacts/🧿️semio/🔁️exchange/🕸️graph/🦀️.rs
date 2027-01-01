//! 🕸️ A domain-neutral graph (nodes, ports, edges, typed attributes, positions) to json, txt, GraphML, node and edge tables and drawings and back, each through the stdio codec that owns the format.

#[path = "🖼️drawing/🦀️.rs"]
pub mod drawing;
#[path = "🕸️graphml/🦀️.rs"]
mod graphml;
#[path = "📋️tables/🦀️.rs"]
pub mod tables;

extern crate semio_framework_value_derive as value_derive;

pub use semio_s_artifact_stdio_exchange_table::Language;
pub use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
pub use semio_s_artifact_stdio_semio_graph_snapshot::schema::snapshot::{GraphEdgeId, GraphNodeId, SemioGraphEdge, SemioGraphNode, SemioGraphPort, SemioGraphPortKind, SemioGraphSnapshot};
pub use semio_s_artifact_stdio_semio_value_model::schema::snapshot::{SemioValue, SemioValueEntry, ValueId};

use semio_framework_pack_json::{from_json_str, to_json_string, JsonMemberPolicy};
use semio_framework_value::{DslValue, Number};
use std::collections::HashSet;
use std::fmt;

const TEXT_HEADER: &str = "semio.graph.exchange 1";

/// 🧳️ One graph with the artifact kind it came from and the document attributes no node or edge holds.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue)]
#[value(rename_all = "camelCase")]
pub struct GraphExchange {
    pub kind: String,
    #[value(default)]
    pub attributes: Vec<SemioValueEntry>,
    pub graph: SemioGraphSnapshot,
}

impl GraphExchange {
    pub fn new(kind: impl Into<String>, graph: SemioGraphSnapshot) -> Self {
        Self { kind: kind.into(), attributes: Vec::new(), graph }
    }

    pub fn attribute(&self, key: &str) -> Option<&SemioValue> {
        property(&self.attributes, key)
    }

    pub fn set_attribute(&mut self, key: &str, value: SemioValue) {
        self.attributes.push(SemioValueEntry { key: key.to_string(), value });
    }

    /// ⚖️ Node ids and edge ids are unique and every edge joins two existing nodes.
    pub fn validate(&self) -> Result<(), GraphError> {
        let mut nodes = HashSet::new();
        for node in &self.graph.nodes {
            if !nodes.insert(node.id.value.as_str()) {
                return Err(GraphError::new(format!("node id {:?} occurs twice", node.id.value)));
            }
        }
        let mut edges = HashSet::new();
        for edge in &self.graph.edges {
            if !edges.insert(edge.id.value.as_str()) {
                return Err(GraphError::new(format!("edge id {:?} occurs twice", edge.id.value)));
            }
            for end in [&edge.source, &edge.target] {
                if !nodes.contains(end.value.as_str()) {
                    return Err(GraphError::new(format!("edge {:?} names the missing node {:?}", edge.id.value, end.value)));
                }
            }
        }
        Ok(())
    }
}

/// 🔎️ The first property under `key`.
pub fn property<'a>(properties: &'a [SemioValueEntry], key: &str) -> Option<&'a SemioValue> {
    properties.iter().find(|entry| entry.key == key).map(|entry| &entry.value)
}

/// 🔢️ A document value as a typed graph value; numbers keep their integer or float class.
pub fn semio_value_of(value: &DslValue) -> SemioValue {
    match value {
        DslValue::Null => SemioValue::Null,
        DslValue::Bool(value) => SemioValue::Bool { value: *value },
        DslValue::Number(Number::UInt(value)) => SemioValue::Int { lexeme: value.to_string() },
        DslValue::Number(Number::Int(value)) => SemioValue::Int { lexeme: value.to_string() },
        DslValue::Number(Number::Float(value)) => SemioValue::Float { lexeme: format!("{value:?}") },
        DslValue::String(value) => SemioValue::Str { value: value.clone() },
        DslValue::Bytes(value) => SemioValue::Bytes { value: value.clone() },
        DslValue::Array(items) => SemioValue::List { items: items.iter().map(semio_value_of).collect() },
        DslValue::Object(entries) => SemioValue::Map { entries: entries.iter().map(|(key, value)| SemioValueEntry { key: key.clone(), value: semio_value_of(value) }).collect() },
    }
}

/// 🔢️ The inverse of [`semio_value_of`]; a value reference reads as its id.
pub fn dsl_value_of(value: &SemioValue) -> DslValue {
    match value {
        SemioValue::Null => DslValue::Null,
        SemioValue::Bool { value } => DslValue::Bool(*value),
        SemioValue::Int { lexeme } => lexeme.parse::<u64>().map(DslValue::uint).or_else(|_| lexeme.parse::<i64>().map(DslValue::int)).unwrap_or_else(|_| DslValue::String(lexeme.clone())),
        SemioValue::Float { lexeme } => lexeme.parse::<f64>().map(DslValue::float).unwrap_or_else(|_| DslValue::String(lexeme.clone())),
        SemioValue::Str { value } => DslValue::String(value.clone()),
        SemioValue::Bytes { value } => DslValue::Bytes(value.clone()),
        SemioValue::List { items } => DslValue::Array(items.iter().map(dsl_value_of).collect()),
        SemioValue::Map { entries } => DslValue::Object(entries.iter().map(|entry| (entry.key.clone(), dsl_value_of(&entry.value))).collect()),
        SemioValue::Ref { id } => DslValue::String(id.value.clone()),
    }
}

/// 🗂️ The formats a graph is written to; [`GraphFormat::importable`] names those read back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GraphFormat {
    Json,
    Txt,
    GraphMl,
    NodesCsv,
    EdgesCsv,
    Xlsx,
    Svg,
    Pdf,
    Png,
}

impl GraphFormat {
    pub const ALL: [GraphFormat; 9] = [Self::Json, Self::Txt, Self::GraphMl, Self::NodesCsv, Self::EdgesCsv, Self::Xlsx, Self::Svg, Self::Pdf, Self::Png];
    pub const IMPORT_EXTENSIONS: [&'static str; 4] = ["json", "txt", "graphml", "xml"];

    pub fn id(self) -> &'static str {
        match self {
            Self::Json => "json",
            Self::Txt => "txt",
            Self::GraphMl => "graphml",
            Self::NodesCsv => "csv-nodes",
            Self::EdgesCsv => "csv-edges",
            Self::Xlsx => "xlsx",
            Self::Svg => "svg",
            Self::Pdf => "pdf",
            Self::Png => "png",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|format| format.id() == id)
    }

    /// 📄️ What follows the document name in a file of this format.
    pub fn file_suffix(self) -> &'static str {
        match self {
            Self::NodesCsv => "-nodes.csv",
            Self::EdgesCsv => "-edges.csv",
            Self::Json => ".json",
            Self::Txt => ".txt",
            Self::GraphMl => ".graphml",
            Self::Xlsx => ".xlsx",
            Self::Svg => ".svg",
            Self::Pdf => ".pdf",
            Self::Png => ".png",
        }
    }

    pub fn media_type(self) -> &'static str {
        match self {
            Self::Json => "application/json",
            Self::Txt => "text/plain",
            Self::GraphMl => "application/graphml+xml",
            Self::NodesCsv | Self::EdgesCsv => "text/csv",
            Self::Xlsx => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            Self::Svg => "image/svg+xml",
            Self::Pdf => "application/pdf",
            Self::Png => "image/png",
        }
    }

    pub fn is_text(self) -> bool {
        !matches!(self, Self::Xlsx | Self::Pdf | Self::Png)
    }

    pub fn importable(self) -> bool {
        matches!(self, Self::Json | Self::Txt | Self::GraphMl)
    }

    /// 🔍️ The importable format of a file name.
    pub fn of_file_name(name: &str) -> Option<Self> {
        match name.rsplit('.').next()?.to_ascii_lowercase().as_str() {
            "json" => Some(Self::Json),
            "txt" => Some(Self::Txt),
            "graphml" | "xml" => Some(Self::GraphMl),
            _ => None,
        }
    }

    pub fn label(self, language: Language) -> &'static str {
        let (en, de) = match self {
            Self::Json => ("JSON (complete)", "JSON (vollständig)"),
            Self::Txt => ("Text (complete)", "Text (vollständig)"),
            Self::GraphMl => ("GraphML (complete)", "GraphML (vollständig)"),
            Self::NodesCsv => ("Node table (CSV)", "Knotentabelle (CSV)"),
            Self::EdgesCsv => ("Edge table (CSV)", "Kantentabelle (CSV)"),
            Self::Xlsx => ("Node and edge tables (XLSX)", "Knoten- und Kantentabellen (XLSX)"),
            Self::Svg => ("Drawing (SVG)", "Zeichnung (SVG)"),
            Self::Pdf => ("Drawing (PDF)", "Zeichnung (PDF)"),
            Self::Png => ("Image (PNG)", "Bild (PNG)"),
        };
        match language {
            Language::En => en,
            Language::De => de,
        }
    }
}

/// 🚫️ Bytes that are not of the format, or content no encoder accepts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphError {
    pub message: String,
}

impl GraphError {
    pub fn new(message: impl fmt::Display) -> Self {
        Self { message: message.to_string() }
    }
}

impl fmt::Display for GraphError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for GraphError {}

/// 🩺️ One thing a format could not hold or a reader could not use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub code: &'static str,
    pub english: String,
    pub german: String,
}

impl Notice {
    pub fn new(code: &'static str, english: impl Into<String>, german: impl Into<String>) -> Self {
        Self { code, english: english.into(), german: german.into() }
    }

    pub fn message(&self, language: Language) -> &str {
        match language {
            Language::En => &self.english,
            Language::De => &self.german,
        }
    }
}

/// 📤️ Encoded bytes and what did not fit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exported {
    pub bytes: Vec<u8>,
    pub notices: Vec<Notice>,
}

/// 📥️ A read graph and what could not be used.
#[derive(Clone, Debug, PartialEq)]
pub struct Imported {
    pub exchange: GraphExchange,
    pub notices: Vec<Notice>,
}

fn attributes_dropped(exchange: &GraphExchange) -> Option<Notice> {
    let count = exchange.attributes.len();
    (count > 0).then(|| Notice::new("graph.document-attributes-dropped", format!("{count} document attribute(s) are not part of this format; use GraphML, JSON or text to re-import"), format!("{count} Dokumentattribut(e) sind nicht Teil dieses Formats; zum erneuten Import GraphML, JSON oder Text verwenden")))
}

fn print_text(exchange: &GraphExchange) -> String {
    format!("{TEXT_HEADER}\nkind {}\nattributes {}\n{}", to_json_string(&exchange.kind), to_json_string(&exchange.attributes), <SemioGraphSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&exchange.graph))
}

fn parse_text(text: &str) -> Result<GraphExchange, GraphError> {
    let mut lines = text.strip_prefix('\u{feff}').unwrap_or(text).splitn(4, '\n');
    if lines.next().map(str::trim_end) != Some(TEXT_HEADER) {
        return Err(GraphError::new(format!("the first line must be {TEXT_HEADER:?}")));
    }
    let kind = lines.next().and_then(|line| line.strip_prefix("kind ")).ok_or_else(|| GraphError::new("the second line must start with `kind `"))?;
    let attributes = lines.next().and_then(|line| line.strip_prefix("attributes ")).ok_or_else(|| GraphError::new("the third line must start with `attributes `"))?;
    let graph = <SemioGraphSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(lines.next().unwrap_or_default()).map_err(GraphError::new)?;
    Ok(GraphExchange { kind: from_json_str(kind.trim_end(), JsonMemberPolicy::Reject).map_err(GraphError::new)?, attributes: from_json_str(attributes.trim_end(), JsonMemberPolicy::Reject).map_err(GraphError::new)?, graph })
}

fn utf8(bytes: &[u8]) -> Result<&str, GraphError> {
    semio_s_artifact_stdio_exchange_table::utf8(bytes).map_err(GraphError::new)
}

/// 📤️ Writes one graph in one format.
pub fn export(exchange: &GraphExchange, format: GraphFormat) -> Result<Exported, GraphError> {
    exchange.validate()?;
    let complete = |bytes: Vec<u8>| Ok(Exported { bytes, notices: Vec::new() });
    match format {
        GraphFormat::Json => complete(to_json_string(exchange).into_bytes()),
        GraphFormat::Txt => complete(print_text(exchange).into_bytes()),
        GraphFormat::GraphMl => complete(graphml::write(exchange)?.into_bytes()),
        GraphFormat::NodesCsv | GraphFormat::EdgesCsv | GraphFormat::Xlsx => tables::export(exchange, format),
        GraphFormat::Svg | GraphFormat::Pdf | GraphFormat::Png => drawing::export(exchange, format),
    }
}

/// 📥️ Reads one graph; only [`GraphFormat::importable`] formats are accepted.
pub fn import(bytes: &[u8], format: GraphFormat) -> Result<Imported, GraphError> {
    let imported = match format {
        GraphFormat::Json => Imported { exchange: from_json_str(utf8(bytes)?, JsonMemberPolicy::Reject).map_err(GraphError::new)?, notices: Vec::new() },
        GraphFormat::Txt => Imported { exchange: parse_text(utf8(bytes)?)?, notices: Vec::new() },
        GraphFormat::GraphMl => graphml::read(utf8(bytes)?)?,
        _ => return Err(GraphError::new(format!("{} cannot be imported", format.id()))),
    };
    imported.exchange.validate()?;
    Ok(imported)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
