//! 🧪️ The canvas edge resolver answers the default-port cases of the Host source fixture.
use super::*;

#[test]
fn canvas_edge_ends_resolve_default_ports_like_the_host_source() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../📥️evaluation-source/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let mut checked = 0;
    for row in fixture["cases"].as_array().unwrap().iter().filter(|row| row["id"].as_str().unwrap().starts_with("default-port-")) {
        let kinds: HistoryFoldIndex<String, OperatorInfo> = row["kindInfos"].as_object().unwrap().iter().map(|(key, value)| (key.clone(), OperatorInfo { id: key.clone(), inputs: value["inputs"].as_array().unwrap().iter().map(|value| neural::ChannelSpec::requires(value.as_str().unwrap(), &[] as &[&str])).collect(), outputs: value["outputs"].as_array().unwrap().iter().map(|value| neural::ChannelSpec::provides(value.as_str().unwrap(), Vec::new())).collect(), ..Default::default() })).collect();
        let widgets: Vec<Widget> = semio_framework_pack_json::from_json_str(&row["widgets"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        for (synapse, expected) in row["synapses"].as_array().unwrap().iter().zip(row["expectedPorts"].as_array().unwrap()) {
            for (end, port, side, list, at) in [("from", "fromPort", PortSide::Output, "outputs", 1), ("to", "toPort", PortSide::Input, "inputs", 3)] {
                let node = synapse[end].as_str().unwrap();
                let kind = row["widgets"].as_array().unwrap().iter().find(|widget| widget["id"] == node).unwrap()["neuronKind"].as_str().unwrap();
                let declared = row["kindInfos"][kind][list].as_array().unwrap().contains(&expected[at]);
                let widget = widgets.iter().find(|widget| widget_id_for(widget) == node).unwrap();
                let projected = semio_framework_artifact_flow_flow::widget_to_dag_node(widget, 0, &OrderedMap::new(), &[], &kinds, (72.0, 14.0));
                let resolved = NodePorts::of(&projected).resolve(synapse[port].as_str().unwrap(), side);
                assert_eq!(resolved.as_deref(), declared.then(|| expected[at].as_str().unwrap()), "{} {end}", row["id"]);
                checked += 1;
            }
        }
        widgets.into_iter().for_each(|widget| widget.retire_cold());
    }
    assert_eq!(checked, 10);
}

#[test]
fn a_mapped_neuron_publishes_its_declared_types_and_list() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🗂️mapped-types/🔣️.json")).unwrap();
    let texts = |value: &serde_json::Value| value.as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_string()).collect::<Vec<_>>();
    let kinds: HistoryFoldIndex<String, OperatorInfo> = fixture["kindInfos"].as_object().unwrap().iter().map(|(key, value)| {
        let channel = |value: &serde_json::Value| {
            let types = texts(&value["valueTypes"]);
            let spec = neural::ChannelSpec::requires(value["name"].as_str().unwrap(), &[] as &[&str]).with_value_types(&types);
            if types.iter().any(|value_type| value_type == "list") { spec.with_cardinality(neural::Cardinality::ZeroOrMore) } else { spec }
        };
        (key.clone(), OperatorInfo { id: key.clone(), inputs: value["inputs"].as_array().unwrap().iter().map(channel).collect(), outputs: value["outputs"].as_array().unwrap().iter().map(channel).collect(), ..Default::default() })
    }).collect();
    let widgets: Vec<Widget> = semio_framework_pack_json::from_json_str(&fixture["widgets"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let synapses: Vec<SynapseSpec> = semio_framework_pack_json::from_json_str(&fixture["synapses"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let types = |node: &str, port: &str, side| widget_port_value_types(node, port, side, &widgets, &synapses, &kinds);
    for row in fixture["outputs"].as_array().unwrap() {
        assert_eq!(types(row["node"].as_str().unwrap(), row["port"].as_str().unwrap(), PortSide::Output), texts(&row["types"]), "{row}");
    }
    for row in fixture["wires"].as_array().unwrap() {
        let (from, to) = (texts(&row["from"]), texts(&row["to"]));
        assert_eq!(port_value_types_compatible(&types(&from[0], &from[1], PortSide::Output), &types(&to[0], &to[1], PortSide::Input)), row["accepted"].as_bool().unwrap(), "{row}");
    }
    widgets.into_iter().for_each(|widget| widget.retire_cold());
}
