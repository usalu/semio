//! 📚️ Trinity Rewriting app — Catalogue panel: the manifest's kinds, dragged or pressed onto the rule, and the shipped examples.

use crate::editor::rewriting::messages::Message;
use crate::editor::rewriting::ui::{rewriting_action, ui_args, ui_label};
use semio_plugin::{tree_item_with_action, tree_item_with_action_draggable, BuiltNode, Locale, PanelTreeBuilder, TreeWindows, UiAssemblyResult};

/// 🧾️ The kinds the working graph's manifest declares.
#[derive(Default)]
pub struct Kinds {
    pub nodes: Vec<String>,
    pub edges: Vec<String>,
}

fn node_row(kind: &String) -> UiAssemblyResult<BuiltNode> {
    let action = rewriting_action("addRuleNode", Some(ui_args([("kind", kind.as_str())])?))?;
    let drag = semio_framework_pack_json::object([("application/x-semio-catalogue-item".to_string(), semio_framework_pack_json::Value::String(semio_framework_pack_json::json!({ "kind": kind.as_str(), "neuronKind": "node" }).to_string()))]);
    tree_item_with_action_draggable(format!("trinity-catalogue.node.{kind}"), ui_label(kind)?, None, action, &drag)
}

fn edge_row(kind: &String) -> UiAssemblyResult<BuiltNode> {
    tree_item_with_action(format!("trinity-catalogue.edge.{kind}"), ui_label(kind)?, None, rewriting_action("changeKind", Some(ui_args([("kind", kind.as_str())])?))?)
}

/// 🖼️ The panel body.
pub fn render(kinds: &Kinds, windows: &TreeWindows<'_>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let examples = crate::editor::rewriting::examples::all();
    PanelTreeBuilder::new("trinity-catalogue")?
        .window_section(windows, "trinity-catalogue.nodes", Some(ui_label(Message::NodeKinds.text(locale))?), true, &kinds.nodes, node_row)?
        .window_section(windows, "trinity-catalogue.edges", Some(ui_label(Message::EdgeKinds.text(locale))?), true, &kinds.edges, edge_row)?
        .window_section(windows, "trinity-catalogue.examples", Some(ui_label(Message::Examples.text(locale))?), true, &examples, |example| {
            tree_item_with_action(format!("trinity-catalogue.example.{}", example.id), ui_label(example.label.resolve(semio_ui_locale::Terminology::default(), locale))?, None, rewriting_action("setActiveExample", Some(ui_args([("exampleId", example.id)])?))?)
        })?
        .selected([])?
        .build()
}
