//! 🔬️ Laws of the private indexes.
use super::PortGraph;
use crate::model::{Edge, Effect, Endpoint, Node, Port, Target, Value};

fn random(state: &mut u64, below: usize) -> usize {
    *state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
    (*state >> 33) as usize % below
}

fn pick(state: &mut u64, graph: &PortGraph) -> Effect {
    let nodes: Vec<String> = graph.nodes().map(|node| node.id.clone()).collect();
    let edges: Vec<String> = graph.edges().map(|edge| edge.id.clone()).collect();
    let fresh = format!("z{}", random(state, 1 << 20));
    let node = nodes.get(random(state, nodes.len().max(1))).cloned().unwrap_or_default();
    let other = nodes.get(random(state, nodes.len().max(1))).cloned().unwrap_or_default();
    let edge = edges.get(random(state, edges.len().max(1))).cloned().unwrap_or_default();
    let kind = ["a", "b", "c"][random(state, 3)].to_string();
    let port = (random(state, 2) == 0).then(|| "p".to_string());
    match random(state, 9) {
        0 => Effect::CreateNode(Node { id: fresh, kind, ports: vec![Port { id: "p".into(), ..Port::default() }], ..Node::default() }),
        1 => Effect::DeleteNode(node),
        2 => Effect::CreateEdge(Edge { id: fresh, kind, source: Endpoint { node, port }, target: Endpoint { node: other, port: None }, ..Edge::default() }),
        3 => Effect::DeleteEdge(edge),
        4 => Effect::SetProperty { target: Target::Node(node), property: "w".into(), value: Some(Value::Number(random(state, 3) as f64)) },
        5 => Effect::SetProperty { target: Target::Edge(edge), property: "w".into(), value: Some(Value::Number(random(state, 3) as f64)) },
        6 => Effect::SetKind { node, kind },
        7 => Effect::Move { node, x: random(state, 3) as f64, y: 0.0 },
        _ => Effect::SetPorts { node, ports: vec![Port { id: "p".into(), kind, ..Port::default() }] },
    }
}

#[test]
fn incremental_indexes_equal_rebuilt_indexes_and_effects_invert() {
    for seed in 0..40 {
        let mut state = seed;
        let mut graph = PortGraph::new();
        let mut inverses = Vec::new();
        for _ in 0..300 {
            let effect = pick(&mut state, &graph);
            if let Ok(inverse) = graph.apply(&effect) {
                inverses.push(inverse);
            }
            let rebuilt = PortGraph::from_parts(graph.nodes().cloned().collect(), graph.edges().cloned().collect()).unwrap();
            assert_eq!(graph.structural_hash(31), rebuilt.structural_hash(31), "seed {seed} {effect:?}");
            assert_eq!((&graph.kinds, &graph.edge_kinds), (&rebuilt.kinds, &rebuilt.edge_kinds));
            for (id, slot) in &graph.nodes {
                let other = &rebuilt.nodes[id];
                assert_eq!((&slot.links, &slot.ports, slot.around), (&other.links, &other.ports, other.around), "seed {seed} {effect:?}");
            }
        }
        for inverse in inverses.iter().rev() {
            graph.apply(inverse).unwrap();
        }
        assert_eq!(graph, PortGraph::new());
        assert_eq!(graph.structural_hash(0), 0);
    }
}

#[test]
fn structural_cycles_count_edge_labels_but_not_lineage() {
    let graph = |label: &str, origin: Option<&str>| PortGraph::from_parts(
        vec![Node { id: "a".into(), ..Node::default() }, Node { id: "b".into(), ..Node::default() }],
        vec![Edge { id: "e".into(), label: label.into(), origin: origin.map(str::to_owned), source: Endpoint { node: "a".into(), port: None }, target: Endpoint { node: "b".into(), port: None }, ..Edge::default() }],
    ).unwrap();
    use semio_framework_value::{FromValue, ToValue};
    let encoded = Edge { id: "e".into(), label: "Feed line".into(), origin: Some("e".into()), ..Edge::default() };
    let value = encoded.to_value();
    assert_eq!(value.get("label").and_then(|v| v.as_str()), Some("Feed line"));
    assert_eq!(value.get("origin").and_then(|v| v.as_str()), Some("e"));
    assert_eq!(Edge::from_value(value).unwrap(), encoded);
    let empty = Edge::default().to_value();
    assert!(empty.get("label").is_none() && empty.get("origin").is_none());
    let left = graph("Feed line", Some("e"));
    let lineage = graph("Feed line", None);
    let other = graph("Other", Some("e"));
    assert_eq!(left.structural_hash(31), lineage.structural_hash(31));
    assert_ne!(left.structural_hash(31), other.structural_hash(31));
    let same = |right: &PortGraph| {
        let mut check = crate::isomorphism::Isomorphism::new(10000, 31);
        loop { if let (Some(answer), _) = check.tick(&left, right) { break answer; } }
    };
    assert!(same(&lineage));
    assert!(!same(&other));
}
