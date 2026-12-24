//! 🔀️ The one rewriting document ↔ neutral graph mapping the graph editor commands and format leaves go through.

use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use semio_framework_value::{FromValue, ToValue};
use semio_s_artifact_stdio_exchange_graph::{dsl_value_of, semio_value_of, GraphError, GraphExchange, Notice, SemioValue};
use semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphSnapshot;
use semio_s_artifact_trinity_jack_semio_content::jack_content_handle;
pub use semio_s_artifact_trinity_rewriting_model::standards::v1::subsets::any::schema::model::{REWRITING_EXPORT_STDIO_KINDS, REWRITING_IMPORT_STDIO_KINDS};

pub const REWRITING_EXCHANGE_KIND: &str = "s.trinity.rewriting";

/// 🗿️ A rewriting document with its composed working graph.
#[derive(Clone, Debug, PartialEq)]
pub struct RewritingDocument {
    pub snapshot: RewritingSnapshot,
    pub content: SemioGraphSnapshot,
}

/// 📤️ The working graph as the graph, the rule and the other parent fields as document attributes.
pub fn to_exchange(document: &RewritingDocument) -> GraphExchange {
    let snapshot = &document.snapshot;
    let mut exchange = GraphExchange::new(REWRITING_EXCHANGE_KIND, document.content.clone());
    exchange.set_attribute("workingGraph", semio_value_of(&snapshot.working_graph.to_value()));
    exchange.set_attribute("rule", semio_value_of(&snapshot.rule.to_value()));
    exchange.set_attribute("parameterBindings", semio_value_of(&snapshot.parameter_bindings.to_value()));
    exchange.set_attribute("ruleLayout", semio_value_of(&snapshot.rule_layout.to_value()));
    exchange
}

fn typed_attribute<T: FromValue>(exchange: &GraphExchange, key: &str) -> Result<T, GraphError> {
    let value = exchange.attribute(key).map(dsl_value_of).ok_or_else(|| GraphError::new(format!("the rewriting attribute {key:?} is missing")))?;
    T::from_value(value).map_err(|error| GraphError::new(format!("the rewriting attribute {key:?}: {}", error.into_message())))
}

/// 📥️ A rewriting graph restores every field; any other graph becomes the working graph of a blank rule.
pub fn from_exchange(exchange: &GraphExchange) -> Result<(RewritingDocument, Vec<Notice>), GraphError> {
    exchange.validate()?;
    let content = exchange.graph.clone();
    let mut notices = Vec::new();
    let snapshot = if exchange.kind == REWRITING_EXCHANGE_KIND {
        RewritingSnapshot {
            working_graph: typed_attribute(exchange, "workingGraph")?,
            rule: typed_attribute(exchange, "rule")?,
            parameter_bindings: typed_attribute(exchange, "parameterBindings")?,
            rule_layout: typed_attribute(exchange, "ruleLayout")?,
        }
    } else {
        if !exchange.attributes.is_empty() {
            let count = exchange.attributes.len();
            notices.push(Notice::new("rewriting.foreign-attributes", format!("{count} document attribute(s) of another graph ignored"), format!("{count} Dokumentattribute eines anderen Graphen ignoriert")));
        }
        let mut snapshot = crate::standards::v1::subsets::any::content::empty_rule_state();
        snapshot.working_graph.content = jack_content_handle(&content);
        snapshot
    };
    Ok((RewritingDocument { snapshot, content }, notices))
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
