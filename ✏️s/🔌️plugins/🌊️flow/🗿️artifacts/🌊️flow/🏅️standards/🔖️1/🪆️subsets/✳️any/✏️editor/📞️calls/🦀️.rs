//! 📞️ The functions of a document and the nodes that call them. Every cluster, at any depth, is a function; a `call` node names it by id, so a rename never breaks a caller.

use crate::editor::flow::edit_rules::{free_node_id, ContentEdit};
use flow::neural::{Atom, ColdRetire, Dictionary, Tree, Value as NeuralValue, CALL_KIND};
use semio_framework_artifact_flow_flow::{call_port_names, call_widget, document_functions, function_mode, Widget, WidgetLayout};
use semio_framework_value::DslValue;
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
    if !edit.content.nodes.iter().any(|node| node.id == id && called_function(node).is_some()) {
        return Err(format!("{id:?} calls no function"));
    }
    if !document_functions(library).iter().any(|(known, ..)| *known == function) {
        return Err(format!("there is no function {function:?}"));
    }
    edit.set_node_value(id, "function", &DslValue::String(function.to_string()))?;
    reshape(edit, library, id);
    Ok(())
}

/// 📐️ After what a function node runs or how it runs it changed: a `call` takes the ports of its function, and a `call` or a cluster loses the wires of the ports it no longer
/// has, in the same edit. A call of a function that is gone keeps its ports and wires.
pub fn reshape(edit: &mut ContentEdit, library: &[Widget], id: &str) {
    let Some(node) = edit.content.nodes.iter().find(|node| node.id == id) else { return };
    let widget = semio_s_artifact_flow_flow_schema::widget_from_node(node);
    let (ports, call) = match &widget {
        Widget::Cluster { id, tree, params, .. } => (Some(call_port_names(id, function_mode(params), tree)), false),
        Widget::Neuron { neuron_kind, params, .. } if neuron_kind == CALL_KIND => {
            let called = params.get("function").and_then(NeuralValue::as_atom).and_then(Atom::as_str);
            (document_functions(library).into_iter().find(|(known, ..)| Some(*known) == called).map(|(known, _, tree)| call_port_names(known, function_mode(params), tree)), true)
        }
        _ => (None, false),
    };
    widget.retire_cold();
    let Some((inputs, outputs)) = ports else { return };
    if call {
        edit.set_param(id, "inputPorts", &semio_framework_pack_json::to_json_string(&inputs));
        edit.set_param(id, "outputPorts", &semio_framework_pack_json::to_json_string(&outputs));
    }
    let gone = |port: &String, ports: &[String]| !port.is_empty() && !ports.contains(port);
    let severed: Vec<String> = edit.content.edges.iter().filter(|edge| (edge.to.node == id && gone(&edge.to.port, &inputs)) || (edge.from.node == id && gone(&edge.from.port, &outputs))).map(|edge| edge.id.clone()).collect();
    for edge in &severed {
        edit.remove_edge(edge);
    }
}

/// 🧭️ The clusters that lead to the function `id`, itself last; `None` for a function that is gone.
pub fn function_path(library: &[Widget], id: &str) -> Option<Vec<String>> {
    fn within(tree: &Tree, id: &str, path: &mut Vec<String>) -> bool {
        tree.neurons.iter().any(|neuron| {
            let Some(body) = neuron.tree.as_deref() else { return false };
            path.push(neuron.id.clone());
            let found = neuron.id == id || within(body, id, path);
            if !found {
                path.pop();
            }
            found
        })
    }
    library.iter().find_map(|widget| {
        let Widget::Cluster { id: top, tree, .. } = widget else { return None };
        let mut path = vec![top.clone()];
        (top == id || within(tree, id, &mut path)).then_some(path)
    })
}

/// 🪆️ The ids of the functions defined inside the cluster node `node`, at any depth.
pub fn nested_functions(node: &FlowNode) -> Vec<String> {
    fn collect(tree: &Tree, found: &mut Vec<String>) {
        for neuron in &tree.neurons {
            if let Some(body) = neuron.tree.as_deref() {
                found.push(neuron.id.clone());
                collect(body, found);
            }
        }
    }
    let mut found = Vec::new();
    if node.kind == "cluster" {
        let widget = semio_s_artifact_flow_flow_schema::widget_from_node(node);
        if let Widget::Cluster { tree, .. } = &widget {
            collect(tree, &mut found);
        }
        widget.retire_cold();
    }
    found
}

fn new_id<'a>(renamed: &'a [(String, String)], id: &str) -> Option<&'a String> {
    renamed.iter().find(|(old, new)| old == id && old != new).map(|(_, new)| new)
}

fn retarget(params: &mut Dictionary, renamed: &[(String, String)]) -> bool {
    let Some(function) = params.get("function").and_then(NeuralValue::as_atom).and_then(Atom::as_str).and_then(|called| new_id(renamed, called)).cloned() else { return false };
    let next = params.clone().insert("function", NeuralValue::Atom(Atom::String(function)));
    std::mem::replace(params, next).retire_cold();
    true
}

fn rename_tree(tree: &mut Tree, at: (&str, &str), renamed: &[(String, String)], moved: &mut Vec<(String, String)>) -> bool {
    let Tree { neurons, synapses } = tree;
    let mut changed = false;
    for neuron in neurons {
        if neuron.kind == CALL_KIND {
            changed |= retarget(&mut neuron.params, renamed);
        }
        let old = neuron.id.clone();
        let new = neuron.tree.is_some().then(|| new_id(renamed, &old)).flatten().cloned().unwrap_or_else(|| old.clone());
        let path = (format!("{}{old}", at.0), format!("{}{new}", at.1));
        if let Some(body) = neuron.tree.as_deref_mut() {
            changed |= rename_tree(body, (&format!("{}/", path.0), &format!("{}/", path.1)), renamed, moved);
        }
        if path.0 != path.1 {
            moved.push(path);
        }
        if old != new {
            for synapse in synapses.iter_mut() {
                if synapse.from == old {
                    synapse.from.clone_from(&new);
                }
                if synapse.to == old {
                    synapse.to.clone_from(&new);
                }
            }
            neuron.id = new;
            changed = true;
        }
    }
    changed
}

/// 🔁️ Gives the functions defined inside `node` their new ids and points every call `node` holds at the new id of its function; `renamed` pairs old with new ids.
/// A call of a function outside the pairs keeps it. A cluster that changes takes the edits made inside it into its body.
pub fn rename_functions(node: &mut FlowNode, renamed: &[(String, String)]) {
    if node.kind != "cluster" && called_function(node).is_none_or(|called| new_id(renamed, &called).is_none()) {
        return;
    }
    let mut widget = semio_s_artifact_flow_flow_schema::widget_from_node(node);
    let changed = match &mut widget {
        Widget::Neuron { params, .. } => retarget(params, renamed),
        Widget::Cluster { tree, flow, .. } => {
            let mut moved = Vec::new();
            let changed = rename_tree(tree, ("", ""), renamed, &mut moved);
            let placed: Vec<_> = moved.iter().filter_map(|(old, new)| flow.nodes.get(old).cloned().map(|held| (old, new, held))).collect();
            for (old, ..) in &placed {
                flow.nodes.remove(*old);
            }
            for (_, new, held) in placed {
                flow.nodes.insert(new.clone(), held);
            }
            changed
        }
        _ => false,
    };
    if changed {
        node.params = semio_s_artifact_flow_flow_schema::flow_content_node_from_working(&widget, None).params;
    }
    widget.retire_cold();
}
