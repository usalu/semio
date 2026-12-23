use super::*;
use semio_framework_artifact_flow_flow::SynapseSpec;
use semio_os_flow::neural::{channel_output, Atom, ColdRetire};

fn dictionary(value: &serde_json::Value) -> Dictionary {
    value.as_object().unwrap().iter().fold(Dictionary::new(), |out, (key, value)| match value.as_str() {
        Some(text) => out.insert(key.clone(), Value::Atom(Atom::String(text.to_owned()))),
        None => out.insert(key.clone(), Value::Dictionary(dictionary(value))),
    })
}

#[test]
fn delivers_every_drawing_of_every_output_wire_once() {
    let laws: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for law in laws.as_array().unwrap() {
        let mut snapshot = FlowHostSnapshot::default();
        snapshot.widgets.clear();
        snapshot.synapses.clear();
        let mut channels = EvalChannels::default();
        for (index, wire) in law["wires"].as_array().unwrap().iter().enumerate() {
            let (to, from, port) = (format!("to-{index}"), format!("from-{index}"), wire["fromPort"].as_str().unwrap());
            snapshot.widgets.push(match wire["to"].as_str().unwrap() {
                "output-preview" => Widget::OutputPreview { id: to.clone(), preview: Dictionary::new(), expanded: Default::default() },
                "output-export" => Widget::OutputExport { id: to.clone(), format: "svg".into() },
                _ => Widget::InputNote { id: to.clone(), text: String::new() },
            });
            snapshot.synapses.push(SynapseSpec { id: format!("wire-{index}"), from: from.clone(), to, from_port: port.into(), to_port: String::new() });
            let delivered = dictionary(&wire["delivers"]);
            channels.outputs.insert(from, if port.is_empty() { delivered } else { channel_output(port, delivered) });
        }
        let mut handles = Vec::new();
        for wire in 0..snapshot.synapses.len() {
            delivered_drawing_handles(&snapshot, &channels, wire, &mut handles).unwrap();
        }
        let expected: Vec<&str> = law["expect"].as_array().unwrap().iter().map(|handle| handle.as_str().unwrap()).collect();
        assert_eq!(handles, expected, "{}", law["name"]);
        channels.retire_cold();
        semio_os_flow::FlowHost::from_host_snapshot(snapshot).retire_cold();
    }
}
