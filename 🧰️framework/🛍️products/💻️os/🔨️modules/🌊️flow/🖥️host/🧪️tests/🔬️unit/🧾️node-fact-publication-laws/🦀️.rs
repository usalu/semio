/// 🧾️ Node fact publication laws: after an evaluation only the nodes whose values changed reach the canvas again.

/// ✉️ The evaluation envelope the browser hands to the canvas, with `values(node index)` on every port.
fn publication_envelope(host: &FlowHost, values: Option<&dyn Fn(usize) -> u64>) -> String {
    let channels = values.map_or(serde_json::Value::Null, |values| {
        host.dag
            .graph
            .host_snapshot
            .nodes
            .iter()
            .map(|node| {
                let index = if node.id == "slider" { 0 } else { node.id[1..].parse::<usize>().expect("numbered step") };
                let held = serde_json::json!({ "$schema": "number", "value": values(index) });
                let ports = |ids: Vec<&str>| ids.into_iter().map(|id| (id.to_string(), held.clone())).collect::<serde_json::Map<_, _>>();
                let row = serde_json::json!({ "in": ports(node.inputs().iter().map(|port| port.id.as_str()).collect()), "out": ports(node.outputs().iter().map(|port| port.id.as_str()).collect()) });
                (node.id.clone(), row)
            })
            .collect::<serde_json::Map<_, _>>()
            .into()
    });
    let source = semio_framework_pack_json::to_string(&FlowHost::scene_evaluation_source(&host.host_snapshot, &host.kind_infos));
    format!(r#"{{"version":1,"channels":{channels},"source":{source},"generation":"0"}}"#)
}

#[test]
fn one_slider_change_publishes_only_the_changed_nodes() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let count = |key: &str| law[key].as_u64().unwrap() as usize;
    let (nodes, downstream) = (count("nodes"), count("downstream"));
    let (before, after) = (law["values"]["before"].as_u64().unwrap(), law["values"]["after"].as_u64().unwrap());

    let mut snapshot = FlowHostSnapshot::default();
    snapshot.widgets = vec![Widget::InputSlider { id: "slider".into(), label: "Number".into(), value: before as f64, min: 0.0, max: 10.0, step: 1.0 }];
    snapshot.widgets.extend((1..nodes).map(|index| Widget::Neuron { id: format!("n{index}"), neuron_kind: "test.step".into(), params: Dictionary::new(), input_ports: vec!["a".into()], output_ports: vec!["b".into()], preview: false }));
    snapshot.synapses = (1..=downstream).map(|index| SynapseSpec { id: format!("s{index}"), from: "slider".into(), to: format!("n{index}"), from_port: "number".into(), to_port: "a".into() }).collect();
    for (index, id) in std::iter::once("slider".to_string()).chain((1..nodes).map(|index| format!("n{index}"))).enumerate() {
        snapshot.layout.insert(id, WidgetLayout { x: (index % 50) as f64 * 400.0, y: (index / 50) as f64 * 300.0 });
    }

    let mut host = FlowHost::from_host_snapshot(snapshot);
    assert_eq!(host.dag.graph.host_snapshot.nodes.len(), nodes);
    host.dag.graph.take_frame_work();
    let published = |host: &FlowHost, step: &str| assert_eq!(host.dag.graph.take_frame_work().facts, law["published"][step].as_u64().unwrap(), "{step}");

    let first = publication_envelope(&host, Some(&|_| before));
    assert!(host.apply_eval_outputs_json(&first).unwrap());
    published(&host, "first");

    host.set_slider_value("slider", after as f64);
    published(&host, "slide");

    let recomputing = publication_envelope(&host, None);
    assert!(host.apply_eval_outputs_json(&recomputing).unwrap());
    published(&host, "recomputing");

    let converged = publication_envelope(&host, Some(&|index| if index <= downstream { after } else { before }));
    assert!(host.apply_eval_outputs_json(&converged).unwrap());
    published(&host, "converged");

    let echo = host.host_snapshot.clone();
    host.resync_host_snapshot_from_scene(echo);
    published(&host, "echo");
    host.retire_cold();
}
