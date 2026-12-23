//! 🧩️ What a paste lays down: a copied fragment, or the ready-made graph of an installed extension named as
//! `template:<id>`. The canvas lays the same tree out in `🕸️NodeGraph/📋️templates/🟦️.ts`; both follow `🧫️cases.json`.

use crate::editor::flow::edit_rules::clipboard_fragment;
use flow::neural::{Atom, ColdRetire, Neuron, Tree, Value as NeuralValue};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_flow::schema::snapshot::{FlowEdge, FlowNode, FlowParam, PortRef, SemioFlowSnapshot};
use std::collections::HashMap;

/// 🔖️ The paste text prefix that names a template by id instead of carrying a fragment.
pub const TEMPLATE_PASTE_PREFIX: &str = "template:";
const CLIPBOARD_SCHEMA: &str = "s.flow.clipboard";
const COLUMN: f64 = 220.0;
const ROW: f64 = 120.0;

/// 📋️ The fragment a paste of `text` lays down.
pub fn pasted_fragment(text: &str) -> Option<SemioFlowSnapshot> {
    match text.strip_prefix(TEMPLATE_PASTE_PREFIX) {
        Some(id) => flow::catalogue::flow_text_surfaces().iter().flat_map(|surface| surface.templates.iter()).find(|template| template.id == id).and_then(|template| template_fragment(&template.tree_json)),
        None => clipboard_fragment(text),
    }
}

/// 🌳️ The template tree as content: sources left, every node one column right of its furthest source.
pub fn template_fragment(tree_json: &str) -> Option<SemioFlowSnapshot> {
    let tree: Tree = semio_framework_pack_json::from_json_str(tree_json, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?;
    let fragment = (!tree.neurons.is_empty()).then(|| laid_out(&tree));
    tree.retire_cold();
    fragment
}

fn laid_out(tree: &Tree) -> SemioFlowSnapshot {
    let mut column: HashMap<&str, usize> = tree.neurons.iter().map(|neuron| (neuron.id.as_str(), 0)).collect();
    let wires: Vec<_> = tree.synapses.iter().filter(|wire| column.contains_key(wire.from.as_str()) && column.contains_key(wire.to.as_str())).collect();
    for _ in 0..tree.neurons.len() {
        let mut moved = false;
        for wire in &wires {
            let next = column.get(wire.from.as_str()).copied().unwrap_or(0) + 1;
            if let Some(held) = column.get_mut(wire.to.as_str()) {
                if next < tree.neurons.len() && next > *held {
                    *held = next;
                    moved = true;
                }
            }
        }
        if !moved {
            break;
        }
    }
    let mut rows: HashMap<usize, usize> = HashMap::new();
    let nodes = tree
        .neurons
        .iter()
        .map(|neuron| {
            let x = column.get(neuron.id.as_str()).copied().unwrap_or(0);
            let y = rows.entry(x).or_insert(0);
            let position = SemioPoint2 { x: x as f64 * COLUMN, y: *y as f64 * ROW };
            *y += 1;
            template_node(neuron, position)
        })
        .collect();
    let edges = wires
        .iter()
        .map(|wire| FlowEdge { id: wire.id.clone(), from: PortRef { node: wire.from.clone(), port: wire.from_port.clone() }, to: PortRef { node: wire.to.clone(), port: wire.to_port.clone() }, kind: "data".into() })
        .collect();
    SemioFlowSnapshot { schema: CLIPBOARD_SCHEMA.into(), nodes, edges }
}

fn template_node(neuron: &Neuron, position: SemioPoint2) -> FlowNode {
    let param = |key: &str, value: String| FlowParam { key: key.into(), value };
    let params = semio_framework_pack_json::to_json_string(&neuron.params);
    let (kind, label, params) = match neuron.tree.as_deref() {
        Some(tree) => {
            let name = neuron.params.get("name").and_then(NeuralValue::as_atom).and_then(Atom::as_str).unwrap_or_default().to_string();
            ("cluster", name.clone(), vec![param("name", name), param("tree", semio_framework_pack_json::to_json_string(tree)), param("params", params)])
        }
        None => ("neuron", "neuron".to_string(), vec![param("neuronKind", neuron.kind.clone()), param("params", params), param("inputPorts", "[]".into()), param("outputPorts", "[]".into()), param("preview", "true".into())]),
    };
    FlowNode { id: neuron.id.clone(), kind: kind.into(), label, params, position }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_template_with_a_cluster_lays_down_as_the_shared_cases_say() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧫️cases.json")).unwrap();
        let fragment = template_fragment(&cases["tree"].to_string()).unwrap();
        let produced: Vec<serde_json::Value> = fragment
            .nodes
            .iter()
            .map(|node| serde_json::json!({ "id": node.id, "kind": node.kind, "label": node.label, "x": node.position.x as i64, "y": node.position.y as i64, "params": node.params.iter().map(|param| param.key.as_str()).collect::<Vec<_>>() }))
            .collect();
        assert_eq!(serde_json::Value::Array(produced), cases["nodes"]);
        assert_eq!(fragment.edges.len(), 1);
    }
}
