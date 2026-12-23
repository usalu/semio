//! 📞️ The functions of a document and the nodes that call them. Every cluster, at any depth, is a function; a `call` node names it by id, so a rename never breaks a caller.

use crate::editor::flow::edit_rules::{free_node_id, ContentEdit};
use flow::neural::{Atom, ColdRetire, Value as NeuralValue, CALL_KIND};
use semio_framework_artifact_flow_flow::{call_widget, derive_call_contracts_from, document_functions, Widget, WidgetLayout};
use semio_s_artifact_stdio_semio_flow::schema::snapshot::{FlowNode, SemioFlowSnapshot};

/// 🧩️ One function a node can call.
#[derive(Clone, Debug, PartialEq)]
pub struct Function {
    pub id: String,
    pub name: String,
}

/// 🗄️ The clusters of `content` as widgets: the definitions its calls resolve against. The caller retires them with [`retire_library`].
pub fn library(content: &SemioFlowSnapshot) -> Vec<Widget> {
    content.nodes.iter().filter(|node| node.kind == "cluster").map(semio_s_artifact_flow_flow_schema::widget_from_node).collect()
}

/// 🧹️ Retires the widgets [`library`] made.
pub fn retire_library(library: Vec<Widget>) {
    library.into_iter().for_each(|widget| widget.retire_cold());
}

/// 📚️ The functions of `content` in document order, outer before inner.
pub fn functions(content: &SemioFlowSnapshot) -> Vec<Function> {
    let library = library(content);
    let found = document_functions(&library).into_iter().map(|(id, name, _)| Function { id: id.to_string(), name: name.to_string() }).collect();
    retire_library(library);
    found
}

/// 🎯️ The function the `call` node `node` names; `None` for every other node.
pub fn called_function(node: &FlowNode) -> Option<String> {
    if node.kind != "neuron" || !node.params.iter().any(|param| param.key == "neuronKind" && param.value == CALL_KIND) {
        return None;
    }
    let widget = semio_s_artifact_flow_flow_schema::widget_from_node(node);
    let function = match &widget {
        Widget::Neuron { params, .. } => params.get("function").and_then(NeuralValue::as_atom).and_then(Atom::as_str).unwrap_or_default().to_string(),
        _ => String::new(),
    };
    widget.retire_cold();
    Some(function)
}

/// ➕️ A new node of `content` that calls `function` at `position`.
pub fn call_node(content: &SemioFlowSnapshot, library: &[Widget], function: &str, position: (f64, f64)) -> Result<FlowNode, String> {
    if !document_functions(library).iter().any(|(id, ..)| *id == function) {
        return Err(format!("there is no function {function:?}"));
    }
    let id = free_node_id("call_1", |candidate| content.nodes.iter().any(|node| node.id == candidate));
    let widget = call_widget(library, function, id);
    let node = semio_s_artifact_flow_flow_schema::flow_content_node_from_working(&widget, Some(&WidgetLayout { x: position.0, y: position.1 }));
    widget.retire_cold();
    Ok(node)
}

/// 🔀️ Makes the `call` node `id` call `function`: its ports become that function's, and the wires of ports it no longer has are removed.
pub fn set_function(edit: &mut ContentEdit, library: &[Widget], id: &str, function: &str) -> Result<(), String> {
    let node = edit.content.nodes.iter().find(|node| node.id == id && called_function(node).is_some()).ok_or_else(|| format!("{id:?} calls no function"))?;
    if !document_functions(library).iter().any(|(known, ..)| *known == function) {
        return Err(format!("there is no function {function:?}"));
    }
    let mut widgets = [semio_s_artifact_flow_flow_schema::widget_from_node(node)];
    if let Widget::Neuron { params, .. } = &mut widgets[0] {
        let next = params.clone().insert("function", NeuralValue::Atom(Atom::String(function.to_string())));
        std::mem::replace(params, next).retire_cold();
    }
    derive_call_contracts_from(&mut widgets, library);
    let [widget] = widgets;
    let changed = semio_s_artifact_flow_flow_schema::flow_content_node_from_working(&widget, None);
    let severed: Vec<String> = match &widget {
        Widget::Neuron { input_ports, output_ports, .. } => edit.content.edges.iter().filter(|edge| (edge.to.node == id && !input_ports.contains(&edge.to.port)) || (edge.from.node == id && !output_ports.contains(&edge.from.port))).map(|edge| edge.id.clone()).collect(),
        _ => Vec::new(),
    };
    widget.retire_cold();
    for edge in &severed {
        edit.remove_edge(edge);
    }
    for param in &changed.params {
        edit.set_param(id, &param.key, &param.value);
    }
    Ok(())
}

/// 🔁️ Points the calls a copied node holds at the new ids of the functions copied with them; `renamed` pairs old with new ids.
pub fn retarget_calls(value: &mut String, renamed: &[(String, String)]) {
    let called = |id: &str| format!("\"function\":\"{id}\"");
    let marker = |at: usize| format!("\"function\":\u{1}{at}\u{1}");
    let moved = || renamed.iter().enumerate().filter(|(_, (old, new))| old != new);
    for (at, (old, _)) in moved() {
        *value = value.replace(&called(old), &marker(at));
    }
    for (at, (_, new)) in moved() {
        *value = value.replace(&marker(at), &called(new));
    }
}
