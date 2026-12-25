//! 🪞️ Pure projections of a borrowed Flow document: the DAG snapshot with resolved ports, the evaluation seeds and the semantic tree.

use super::*;

/// 🪞️ Projects a document into DAG nodes and acyclic edges with resolved ports, before any node is measured to fit.
pub fn flow_dag_snapshot(host_snapshot:&dyn FlowSnapshotSource,kind_infos:&HistoryFoldIndex<String,OperatorInfo>)->DagHostSnapshot{
    let index = semio_framework_artifact_flow_flow::FlowGraphIndex::new(host_snapshot.widgets(), host_snapshot.synapses());
    let mut seen = BTreeSet::new();
    let mut nodes: Vec<DagNodeSpec> = host_snapshot
        .widgets()
        .iter()
        .filter(|widget| seen.insert(widget_id_for(widget)))
        .enumerate()
        .map(|(i, widget)| {
            let wires = index.incident(widget_id_for(widget));
            widget_to_dag_node(widget, i, host_snapshot.layout(), &wires, kind_infos, widget_node_size(widget, &wires, kind_infos))
        })
        .collect();
    let mapped = index.list_mapped(kind_infos);
    for node in &mut nodes {
        if let DagNodeKind::Computation { outputs, .. } = &mut node.kind {
            if mapped.contains(node.id.as_str()) {
                outputs.iter_mut().for_each(|port| semio_framework_artifact_flow_flow::publish_list_type(&mut port.value_type));
            }
        }
    }
    let edges: Vec<DagHostSnapshotEdge> = {
        let ports: BTreeMap<&str, NodePorts<'_>> = nodes.iter().map(|node| (node.id.as_str(), NodePorts::of(node))).collect();
        let resolve = |id: &str, requested: &str, side: PortSide| ports.get(id).and_then(|found| found.resolve(requested, side)).unwrap_or_else(|| requested.to_string());
        index
            .acyclic_wires()
            .into_iter()
            .map(|syn| {
                let from_port = resolve(&syn.from, &syn.from_port, PortSide::Output);
                let to_port = resolve(&syn.to, &syn.to_port, PortSide::Input);
                DagHostSnapshotEdge { id: syn.id.clone(), source: semio_os_infinite_directed_presentation::dag_endpoint(&syn.from, &from_port), target: semio_os_infinite_directed_presentation::dag_endpoint(&syn.to, &to_port), route_style: EdgeRouteStyle::default(), properties: PropertyBag::new() }
            })
            .collect()
    };
    DagHostSnapshot { schema: "dag.hostDocument".into(), camera: semio_os_infinite_directed_presentation::DagCamera { x: host_snapshot.camera().x, y: host_snapshot.camera().y, zoom: host_snapshot.camera().zoom }, nodes, edges }
}

/// 🌱️ Borrows input widgets to construct exactly the evaluator seed rows.
pub fn flow_seeds(host_snapshot:&dyn FlowSnapshotSource)->HashMap<String,Dictionary>{
    let mut seeds = HashMap::new();let mut seen=BTreeSet::new();
    for widget in host_snapshot.widgets().iter().filter(|widget|seen.insert(widget_id_for(widget))) {
        match widget {
            Widget::InputSlider { id, value, .. } => {
                seeds.insert(id.clone(), channel_output("number", Dictionary::with_schema("number").insert("value", NeuralValue::Atom(Atom::Decimal(*value)))));
            }
            Widget::InputNote { id, text } => {
                seeds.insert(id.clone(), channel_output("text", Dictionary::with_schema("text").insert("value", NeuralValue::Atom(Atom::String(text.clone())))));
            }
            Widget::InputImage { id, src } => {
                seeds.insert(id.clone(), channel_output("image", Dictionary::with_schema("image").insert("dataUrl", NeuralValue::Atom(Atom::String(src.clone())))));
            }
            _ => {}
        }
    }
    seeds
}

/// 🌳️ Compiles the same semantic tree directly from an immutable Flow document.
pub fn flow_tree(host_snapshot:&dyn FlowSnapshotSource,kind_infos:&HistoryFoldIndex<String,OperatorInfo>)->Tree{
    let fixture = flow_dag_snapshot(host_snapshot,kind_infos);
    let (nodes, edges) = dag_host_snapshot_execution_rows(&fixture);
    let mut tree = flow_tree_from_dag(&nodes, &edges);
    neural::insert_conversions(&mut tree, &|kind| kind_infos.get(kind), &semio_os_flow_operators::flow_conversion_between);
    tree
}

/// 🔗️ Converts the execution rows of a DAG into the neural tree.
pub fn flow_tree_from_dag(nodes: &[WireNode], edges: &[WireEdge]) -> Tree {
    let neurons = nodes
        .iter()
        .map(|node| {
            let mut params = dictionary_from_property_bag(&node.properties);
            if node.kind == CLUSTER_KIND {
                if let Some(PropertyValue::String(name)) = node.properties.get("name") {
                    params = params.insert("name", NeuralValue::Atom(Atom::String(name.clone())));
                }
            }
            let nested = if node.kind == CLUSTER_KIND { cluster_tree_from_node(node).map(Box::new) } else { None };
            Neuron { id: node.id.clone(), kind: node.kind.clone(), params, tree: nested }
        })
        .collect();
    let synapses = edges.iter().enumerate().map(|(index, edge)| Synapse { id: format!("synapse-{index}"), from: edge.from.clone(), to: edge.to.clone(), from_port: edge.from_port.clone(), to_port: edge.to_port.clone() }).collect();
    Tree { neurons, synapses }
}

fn cluster_tree_from_node(node: &WireNode) -> Option<Tree> {
    cluster_tree_from_property(node.properties.get("clusterTree")?).ok()
}

fn dictionary_from_property_bag(bag: &PropertyBag) -> Dictionary {
    let mut dict = Dictionary::new();
    for (key, value) in bag {
        dict = dict.insert(key, property_value_to_neural(value));
    }
    dict
}

fn property_value_to_neural(value: &PropertyValue) -> NeuralValue {
    match value {
        PropertyValue::String(s) => NeuralValue::Atom(Atom::String(s.clone())),
        PropertyValue::Number(n) => NeuralValue::Atom(Atom::Decimal(*n)),
        PropertyValue::Bool(b) => NeuralValue::Atom(Atom::Boolean(*b)),
        PropertyValue::Null => NeuralValue::Atom(Atom::Null),
        PropertyValue::Array(items) => {
            let mut dict = Dictionary::new();
            for (index, row) in items.iter().enumerate() {
                dict = dict.insert(index.to_string(), property_value_to_neural(row));
            }
            NeuralValue::Dictionary(dict)
        }
        PropertyValue::Object(map) => {
            let mut dict = Dictionary::new();
            for (key, row) in map {
                dict = dict.insert(key, property_value_to_neural(row));
            }
            NeuralValue::Dictionary(dict)
        }
    }
}
