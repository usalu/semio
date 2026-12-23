//! 📞️ The context menu rows of the document's functions: call one, make a cluster reusable, choose what a call calls. A call also offers to open its definition.

use super::*;
use crate::editor::flow::calls::function_path;
use semio_framework_artifact_flow_flow::{document_functions, neural};

/// 🎯️ What the node under the pointer is to the functions: a function itself, or a call of the one named.
pub(super) enum HitFunction<'a> {
    None,
    Defines(&'a str),
    Calls(&'a str, &'a str),
}

/// 🗣️ The id of the function `params` names.
fn called(params: &neural::Dictionary) -> &str {
    params.get("function").and_then(neural::Value::as_atom).and_then(neural::Atom::as_str).unwrap_or_default()
}

/// 🔎️ What the node `id` of the level showing `tree`, else of the document's own graph, is.
pub(super) fn hit_function<'a>(widgets: &'a [Widget], tree: Option<&'a neural::Tree>, id: &'a str) -> HitFunction<'a> {
    match tree {
        Some(tree) => match tree.neurons.iter().find(|neuron| neuron.id == id) {
            Some(neuron) if neuron.tree.is_some() => HitFunction::Defines(id),
            Some(neuron) if neuron.kind == neural::CALL_KIND => HitFunction::Calls(id, called(&neuron.params)),
            _ => HitFunction::None,
        },
        None => widgets
            .iter()
            .find_map(|widget| match widget {
                Widget::Cluster { id: found, .. } if found == id => Some(HitFunction::Defines(id)),
                Widget::Neuron { id: found, neuron_kind, params, .. } if found == id && neuron_kind == neural::CALL_KIND => Some(HitFunction::Calls(id, called(params))),
                _ => None,
            })
            .unwrap_or(HitFunction::None),
    }
}

/// 🧩️ Appends the rows: on empty canvas one call per function, on a function a further call of it, on a call the function to call.
pub(super) fn function_rows<'a>(menu: semio_plugin::Menu<'a>, view_state: &semio_plugin::ViewModel, widgets: &[Widget], path: &[String], hit: HitFunction<'_>, empty: bool, at: (f64, f64)) -> semio_plugin::Menu<'a> {
    let functions = document_functions(widgets);
    let words = |english: String, german: String| Some(semio_plugin::surface_name(view_state.locale, &english, &german).into());
    let edit = |operation: semio_framework_value::DslValue| {
        Some(if path.is_empty() { semio_plugin::dsl_value!({ "operations": [operation] }) } else { semio_plugin::dsl_value!({ "path": path.to_vec(), "operations": [operation] }) })
    };
    let insert = |id: String, label, function: &str| ContextMenuItemSpec { id, label, icon: Some("plus".into()), action: Some("nodeGraphEdit".into()), args: edit(semio_plugin::dsl_value!({ "operation": "insert", "kind": "call", "neuronKind": function, "x": at.0, "y": at.1 })), ..Default::default() };
    let definition = match &hit {
        HitFunction::Calls(_, current) => function_path(widgets, current),
        _ => None,
    };
    menu.group("actions", |group| {
        let group = match definition {
            Some(target) => group.item(ContextMenuItemSpec {
                id: "open-definition".into(),
                label: words("Go to definition".into(), "Zur Definition".into()),
                icon: Some("box".into()),
                action: Some("setClusterView".into()),
                args: Some(semio_plugin::dsl_value!({ "view": { "path": target, "open": true } })),
                ..Default::default()
            }),
            None => group,
        };
        match hit {
            HitFunction::Defines(node) => group.item(insert("reuse-function".into(), words("Reuse as function".into(), "Als Funktion wiederverwenden".into()), node)),
            HitFunction::Calls(node, current) => functions.iter().fold(group, |group, (function, name, _)| {
                group.item(ContextMenuItemSpec {
                    id: format!("call-function-{function}"),
                    label: words(format!("Function: {name}"), format!("Funktion: {name}")),
                    checked: Some(*function == current),
                    action: Some("nodeGraphEdit".into()),
                    args: edit(semio_plugin::dsl_value!({ "operation": "setNodeParam", "nodeId": node, "key": "function", "value": *function })),
                    ..Default::default()
                })
            }),
            HitFunction::None if empty => functions.iter().fold(group, |group, (function, name, _)| group.item(insert(format!("call-{function}"), words(format!("Call {name}"), format!("{name} aufrufen")), function))),
            HitFunction::None => group,
        }
    })
}
