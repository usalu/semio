//! 🔀️ The one DAG document ↔ neutral graph mapping the graph editor commands and format leaves go through.

use crate::{DagScene, DagSnapshot};
use semio_s_artifact_dag_dag_inferences::{dag_content_handle, dag_content_snapshot, dag_scene_of_content, DagContentChild};
use semio_s_artifact_stdio_exchange_graph::{dsl_value_of, semio_value_of, GraphError, GraphExchange, Notice, SemioValue};
use semio_framework_value::{FromValue, ToValue};

pub const DAG_EXCHANGE_KIND: &str = "s.dag.dag";
pub const DAG_IMPORT_STDIO_KINDS: &[&str] = &["stdio.json", "stdio.txt", "stdio.xml"];
pub const DAG_EXPORT_STDIO_KINDS: &[&str] = &["stdio.json", "stdio.txt", "stdio.xml", "stdio.csv", "stdio.xlsx", "stdio.svg", "stdio.pdf", "stdio.png"];

/// 📥️ [`DAG_IMPORT_STDIO_KINDS`] as owned kind ids.
pub fn import_stdio_kinds() -> Vec<String> {
    DAG_IMPORT_STDIO_KINDS.iter().map(|kind| kind.to_string()).collect()
}

/// 📤️ [`DAG_EXPORT_STDIO_KINDS`] as owned kind ids.
pub fn export_stdio_kinds() -> Vec<String> {
    DAG_EXPORT_STDIO_KINDS.iter().map(|kind| kind.to_string()).collect()
}

/// 🗿️ A DAG document with its composed graph: the parent snapshot and the scene of its `content` child.
#[derive(Clone, Debug, PartialEq)]
pub struct DagDocument {
    pub snapshot: DagSnapshot,
    pub scene: DagScene,
}

/// 📤️ Nodes and edges as the graph, the parent fields as document attributes.
pub fn to_exchange(document: &DagDocument) -> GraphExchange {
    let mut exchange = GraphExchange::new(DAG_EXCHANGE_KIND, dag_content_snapshot(&document.scene));
    exchange.set_attribute("schema", SemioValue::Str { value: document.snapshot.schema.clone() });
    exchange.set_attribute("content", semio_value_of(&document.snapshot.content.to_value()));
    exchange
}

/// 📥️ A DAG graph restores every field; any other graph becomes a new DAG document and reports what was left out.
pub fn from_exchange(exchange: &GraphExchange) -> Result<(DagDocument, Vec<Notice>), GraphError> {
    exchange.validate()?;
    let scene = dag_scene_of_content(&exchange.graph);
    let mut notices = Vec::new();
    let snapshot = if exchange.kind == DAG_EXCHANGE_KIND {
        let Some(SemioValue::Str { value: schema }) = exchange.attribute("schema") else {
            return Err(GraphError::new("the DAG attribute \"schema\" is missing or is not text"));
        };
        let content = exchange.attribute("content").map(dsl_value_of).ok_or_else(|| GraphError::new("the DAG attribute \"content\" is missing"))?;
        let content = DagContentChild::from_value(content).map_err(|error| GraphError::new(error.into_message()))?;
        DagSnapshot { schema: schema.clone(), content }
    } else {
        if !exchange.attributes.is_empty() {
            let count = exchange.attributes.len();
            notices.push(Notice::new("dag.foreign-attributes", format!("{count} document attribute(s) of another graph ignored"), format!("{count} Dokumentattribute eines anderen Graphen ignoriert")));
        }
        DagSnapshot { schema: crate::DAG_DOCUMENT_SCHEMA.into(), content: dag_content_handle(&dag_content_snapshot(&scene)) }
    };
    let kept = dag_content_snapshot(&scene);
    if kept.nodes != exchange.graph.nodes || kept.edges != exchange.graph.edges {
        notices.push(Notice::new("dag.graph-adjusted", "parts of the graph that a DAG cannot hold were adjusted", "Teile des Graphen, die ein DAG nicht darstellen kann, wurden angepasst"));
    }
    Ok((DagDocument { snapshot, scene }, notices))
}

//#region 🧪️Tests
//#region 🍃️Leaves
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
//#endregion 🍃️Leaves

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
