use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_flow::schema::mutations::SemioFlowMutation;
use semio_s_artifact_stdio_semio_flow::schema::snapshot::{FlowEdge, FlowNode, PortRef, SemioFlowSnapshot};
#[allow(unused_imports)]
use semio_s_artifact_stdio_semio_flow::schema::mutations::{insert_edge, insert_node, remove_edge, remove_node, set_edge_endpoints, set_node_param, set_node_position};
use crate::editor::flow::edit_rules::*;
use semio_s_artifact_stdio_semio_flow::schema::mutations::{diff_semio_flow_mutation, inverse_semio_flow_mutation};
use semio_s_artifact_stdio_semio_flow::schema::snapshot::FlowParam;

fn node(id: &str, kind: &str, params: &[(&str, &str)], x: f64) -> FlowNode {
    FlowNode { id: id.into(), kind: kind.into(), label: id.into(), params: params.iter().map(|(key, value)| FlowParam { key: (*key).into(), value: (*value).into() }).collect(), position: SemioPoint2 { x, y: 0.0 } }
}

fn edge(id: &str, from: (&str, &str), to: (&str, &str)) -> FlowEdge {
    FlowEdge { id: id.into(), from: PortRef { node: from.0.into(), port: from.1.into() }, to: PortRef { node: to.0.into(), port: to.1.into() }, kind: "data".into() }
}

fn base() -> SemioFlowSnapshot {
    SemioFlowSnapshot {
        nodes: vec![node("a", "inputSlider", &[("value", "1")], 0.0), node("m", "math.add", &[("inputPorts", "[\"0\",\"1\"]")], 100.0), node("c", "outputPreview", &[], 200.0)],
        edges: vec![edge("e0", ("a", "out"), ("m", "0")), edge("e1", ("a", "out"), ("m", "1")), edge("e2", ("m", "out"), ("c", "in"))],
        ..SemioFlowSnapshot::default()
    }
}

fn forward(state: &SemioFlowSnapshot, leaf: &SemioFlowMutation) -> SemioFlowSnapshot {
    let outcome = diff_semio_flow_mutation(leaf, state);
    assert!(outcome.worst_level().is_none_or(|level| level < semio_framework_diagnostic::Severity::Error), "{leaf:?} refused: {:?}", outcome.messages());
    semio_os_kernel::apply_diff_cold(outcome.diff(), state).expect("a leaf diff applies to the state it was computed from")
}

fn by_id(mut snapshot: SemioFlowSnapshot) -> SemioFlowSnapshot {
    snapshot.nodes.sort_by(|a, b| a.id.cmp(&b.id));
    snapshot.edges.sort_by(|a, b| a.id.cmp(&b.id));
    snapshot
}

fn assert_leaves_reproduce_the_content_and_undo_restores_it(edit: &ContentEdit) {
    let (mut state, mut undo) = (base(), Vec::new());
    for leaf in &edit.leaves {
        undo.push(inverse_semio_flow_mutation(leaf, &state).expect("a leaf has a concrete inverse"));
        state = forward(&state, leaf);
    }
    assert_eq!(by_id(state.clone()), by_id(edit.content.clone()), "the leaves carry the base content to the gesture's working content");
    for rows in undo.iter().rev() {
        for row in rows.iter().rev() {
            state = forward(&state, row);
        }
    }
    assert_eq!(by_id(state), by_id(base()), "undo, last leaf first, restores the base content");
}

#[test]
fn removing_a_middle_node_severs_its_wires_first_and_undo_restores_it_in_place() {
    let mut edit = ContentEdit::new(base());
    assert!(edit.remove(&["m".to_string()], &[]));
    assert!(matches!(edit.leaves.as_slice(), [SemioFlowMutation::RemoveEdge(_), SemioFlowMutation::RemoveEdge(_), SemioFlowMutation::RemoveEdge(_), SemioFlowMutation::RemoveNode(_)]), "{:?}", edit.leaves);
    assert_leaves_reproduce_the_content_and_undo_restores_it(&edit);
    assert!(!ContentEdit::new(base()).remove(&["absent".to_string()], &["absent".to_string()]));
}

#[test]
fn renaming_a_middle_node_keeps_its_position_in_the_child_and_repoints_its_wires() {
    let mut edit = ContentEdit::new(base());
    assert!(edit.rename_node("m", "sum"));
    assert_eq!(edit.content.nodes.iter().map(|node| node.id.as_str()).collect::<Vec<_>>(), vec!["a", "sum", "c"]);
    assert!(edit.content.edges.iter().all(|edge| edge.from.node != "m" && edge.to.node != "m"));
    assert_leaves_reproduce_the_content_and_undo_restores_it(&edit);
}

#[test]
fn connecting_replaces_the_wire_entering_the_same_port() {
    let mut edit = ContentEdit::new(base());
    edit.connect(edge("e3", ("a", "out"), ("c", "in")));
    assert!(matches!(edit.leaves.as_slice(), [SemioFlowMutation::RemoveEdge(removed), SemioFlowMutation::InsertEdge(_)] if removed.id == "e2"), "{:?}", edit.leaves);
    assert_leaves_reproduce_the_content_and_undo_restores_it(&edit);
}

#[test]
fn inserting_an_input_port_in_the_middle_shifts_the_wires_at_or_past_it() {
    let mut edit = ContentEdit::new(base());
    edit.insert_port("m", true, 1, &["0".to_string(), "1".to_string(), "2".to_string()]);
    let targets: Vec<(&str, &str)> = edit.content.edges.iter().filter(|edge| edge.to.node == "m").map(|edge| (edge.id.as_str(), edge.to.port.as_str())).collect();
    assert_eq!(targets, vec![("e0", "0"), ("e1", "2")]);
    assert!(matches!(edit.leaves.as_slice(), [SemioFlowMutation::SetNodeParam(ports), SemioFlowMutation::SetEdgeEndpoints(moved)] if ports.key == "inputPorts" && moved.id == "e1"), "{:?}", edit.leaves);
    assert_leaves_reproduce_the_content_and_undo_restores_it(&edit);
}

#[test]
fn positions_and_params_are_single_absolute_leaves_and_restating_them_is_nothing() {
    let mut edit = ContentEdit::new(base());
    assert!(edit.set_position("a", 40.0, 0.0) && !edit.set_position("a", 40.0, 0.0));
    assert!(edit.set_param("a", "value", "6") && !edit.set_param("a", "value", "6") && edit.set_param("a", "max", "9") && !edit.set_param("absent", "k", "v"));
    assert_eq!(edit.leaves.len(), 3);
    assert_leaves_reproduce_the_content_and_undo_restores_it(&edit);
}

fn authoring() -> serde_json::Value {
    serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../🧫️fixtures/🧫️graph-authoring/🔣️.json")).expect("the neutral authoring corpus")
}

fn decoded<T: semio_framework_value::FromValue>(value: &serde_json::Value) -> T {
    semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("a corpus value decodes")
}

fn texts(value: &serde_json::Value) -> Vec<String> {
    value.as_array().expect("a corpus list").iter().map(|item| item.as_str().expect("a corpus text").to_string()).collect()
}

fn port(value: &serde_json::Value) -> PortRef {
    let end = texts(value);
    PortRef { node: end[0].clone(), port: end[1].clone() }
}

#[test]
fn a_copy_holds_the_selected_nodes_and_the_wires_between_them() {
    let corpus = authoring();
    let content: SemioFlowSnapshot = decoded(&corpus["content"]);
    for case in corpus["copy"].as_array().unwrap() {
        let copied = copy_nodes(&content, &texts(&case["select"]));
        let nodes: Vec<String> = copied.iter().flat_map(|fragment| fragment.nodes.iter().map(|node| node.id.clone())).collect();
        let edges: Vec<String> = copied.iter().flat_map(|fragment| fragment.edges.iter().map(|edge| edge.id.clone())).collect();
        assert_eq!((nodes, edges), (texts(&case["nodes"]), texts(&case["edges"])), "{}", case["id"]);
        if let Some(fragment) = copied {
            assert_eq!(clipboard_fragment(&clipboard_text(&fragment)), Some(fragment), "{}", case["id"]);
        }
    }
    for text in texts(&corpus["refusedClipboards"]) {
        assert_eq!(clipboard_fragment(&text), None, "{text:?}");
    }
    for case in corpus["freeIds"].as_array().unwrap() {
        let taken = texts(&case["taken"]);
        assert_eq!(free_node_id(case["id"].as_str().unwrap(), |id| taken.iter().any(|known| known == id)), case["free"].as_str().unwrap());
    }
}

#[test]
fn a_paste_lays_new_nodes_and_wires_down_under_free_ids() {
    let corpus = authoring();
    let content: SemioFlowSnapshot = decoded(&corpus["content"]);
    for case in corpus["paste"].as_array().unwrap() {
        let fragment = copy_nodes(&content, &texts(&case["select"])).expect("a copy");
        let mut edit = ContentEdit::new(content.clone());
        let at = case["at"].as_array().map(|at| (at[0].as_f64().unwrap(), at[1].as_f64().unwrap()));
        let ids = edit.paste(&fragment, at);
        let placed: Vec<(String, f64, f64)> = edit.content.nodes[content.nodes.len()..].iter().map(|node| (node.id.clone(), node.position.x, node.position.y)).collect();
        let expected: Vec<(String, f64, f64)> = case["nodes"].as_array().unwrap().iter().map(|node| (node["id"].as_str().unwrap().to_string(), node["x"].as_f64().unwrap(), node["y"].as_f64().unwrap())).collect();
        assert_eq!(placed, expected, "{}", case["id"]);
        assert_eq!(ids, expected.iter().map(|node| node.0.clone()).collect::<Vec<_>>());
        let wires: Vec<(String, PortRef, PortRef)> = edit.content.edges[content.edges.len()..].iter().map(|edge| (edge.id.clone(), edge.from.clone(), edge.to.clone())).collect();
        let drawn: Vec<(String, PortRef, PortRef)> = case["edges"].as_array().unwrap().iter().map(|edge| (edge["id"].as_str().unwrap().to_string(), port(&edge["from"]), port(&edge["to"]))).collect();
        assert_eq!(wires, drawn, "{}", case["id"]);
    }
}

#[test]
fn an_edited_value_lands_where_its_node_keeps_it_and_a_wrong_one_is_refused() {
    let corpus = authoring();
    let content: SemioFlowSnapshot = decoded(&corpus["content"]);
    for case in corpus["values"].as_array().unwrap() {
        let mut edit = ContentEdit::new(content.clone());
        let id = case["node"].as_str().unwrap();
        edit.set_node_value(id, case["key"].as_str().unwrap(), &decoded(&case["value"])).unwrap_or_else(|reason| panic!("{}: {reason}", case["id"]));
        let node = edit.content.nodes.iter().find(|node| node.id == id).unwrap();
        let held = |key: &str| node.params.iter().find(|param| param.key == key).map(|param| param.value.as_str());
        if let Some(params) = case.get("params") {
            assert_eq!(&serde_json::from_str::<serde_json::Value>(held("params").unwrap()).unwrap(), params, "{}", case["id"]);
        }
        for (key, value) in case["fields"].as_object().into_iter().flatten() {
            assert_eq!(held(key), value.as_str(), "{}", case["id"]);
        }
        if let Some(label) = case["label"].as_str() {
            assert_eq!(node.label, label, "{}", case["id"]);
        }
    }
    for case in corpus["refusedValues"].as_array().unwrap() {
        let mut edit = ContentEdit::new(content.clone());
        assert!(edit.set_node_value(case["node"].as_str().unwrap(), case["key"].as_str().unwrap(), &decoded(&case["value"])).is_err(), "{case}");
        assert!(edit.leaves.is_empty());
    }
}

#[test]
fn a_moved_wire_end_keeps_its_id_and_takes_the_port_over() {
    let corpus = authoring();
    let content: SemioFlowSnapshot = decoded(&corpus["content"]);
    for case in corpus["reconnect"].as_array().unwrap() {
        let mut edit = ContentEdit::new(content.clone());
        let moved = edit.reconnect(case["edge"].as_str().unwrap(), port(&case["from"]), port(&case["to"]));
        assert_eq!(moved, !case["edges"].is_null(), "{}", case["id"]);
        if moved {
            assert_eq!(edit.content.edges.iter().map(|edge| edge.id.clone()).collect::<Vec<_>>(), texts(&case["edges"]), "{}", case["id"]);
        }
    }
}

/// 🪪️ Two replicas that make the same gesture at once mint different node and wire ids, and every leaf names them as the content does.
#[test]
fn two_replicas_gesturing_at_once_mint_different_ids() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧫️replica-ids/🔣️.json")).expect("the replica id corpus");
    let text = |value: &serde_json::Value| value.as_str().unwrap().to_string();
    let names = |value: &serde_json::Value| value.as_array().unwrap().iter().map(|name| name.as_str().unwrap().to_string()).collect::<Vec<_>>();
    let wire = |value: &serde_json::Value| edge(value[0].as_str().unwrap(), (value[1].as_str().unwrap(), value[2].as_str().unwrap()), (value[3].as_str().unwrap(), value[4].as_str().unwrap()));
    let drawn = |content: &SemioFlowSnapshot| {
        let mut nodes: Vec<String> = content.nodes.iter().map(|node| node.id.clone()).collect();
        let mut wires: Vec<[String; 5]> = content.edges.iter().map(|edge| [edge.id.clone(), edge.from.node.clone(), edge.from.port.clone(), edge.to.node.clone(), edge.to.port.clone()]).collect();
        nodes.sort();
        wires.sort();
        serde_json::json!({ "nodes": nodes, "wires": wires })
    };
    for case in corpus["cases"].as_array().unwrap() {
        let base = SemioFlowSnapshot { nodes: names(&case["base"]["nodes"]).iter().map(|id| node(id, "neuron", &[], 0.0)).collect(), edges: case["base"]["wires"].as_array().unwrap().iter().map(wire).collect(), ..SemioFlowSnapshot::default() };
        for (seed, expected) in corpus["seeds"].as_array().unwrap().iter().zip(case["replicas"].as_array().unwrap()) {
            let mut edit = ContentEdit::new(base.clone());
            for op in case["ops"].as_array().unwrap() {
                if let Some(id) = op.get("add") {
                    edit.insert_node(node(&text(id), "neuron", &[], 0.0));
                } else if let Some(added) = op.get("wire") {
                    edit.connect(wire(added));
                } else if let Some(removed) = op.get("remove") {
                    edit.remove(&names(removed), &[]);
                } else if let Some(copied) = op.get("copy") {
                    let fragment = copy_nodes(&edit.content, &names(copied)).expect("a copy");
                    edit.paste(&fragment, None);
                }
            }
            edit.replica_unique(&base, &text(seed));
            assert_eq!(&drawn(&edit.content), expected, "{}", case["id"]);
            let folded = edit.leaves.iter().fold(base.clone(), |state, leaf| forward(&state, leaf));
            assert_eq!(drawn(&folded), drawn(&edit.content), "{}", case["id"]);
        }
    }
}
