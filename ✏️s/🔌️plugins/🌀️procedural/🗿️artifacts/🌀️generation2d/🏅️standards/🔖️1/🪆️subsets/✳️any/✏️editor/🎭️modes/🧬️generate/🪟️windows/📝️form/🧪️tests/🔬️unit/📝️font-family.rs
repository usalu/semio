use super::*;
use semio_framework_artifact_flow_flow::SynapseSpec;

#[test]
fn font_family_choices_follow_connected_text_variables() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️font-family.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let schema = case["schema"].as_str().unwrap();
        let mut host = FlowHostSnapshot::default();
        host.replace_widgets(vec![Widget::Variable { id: id.into(), name: id.into(), schema: schema.into() }, Widget::Neuron { id: "target".into(), neuron_kind: case["targetKind"].as_str().unwrap().into(), params: Default::default(), input_ports: vec![], output_ports: vec![], preview: true }]);
        host.synapses = if case["connected"].as_bool().unwrap() { vec![SynapseSpec { id: "edge".into(), from: id.into(), to: "target".into(), from_port: "value".into(), to_port: case["targetPort"].as_str().unwrap().into() }] } else { vec![] };
        for locale in ["en", "de"] {
            let label = fixture["labels"][locale].as_str().unwrap();
            let producer = TextFamilyFormProducer::new(&host, label);
            let spec = flow_host_snapshot_to_form_spec(&host, &producer);
            let block = spec.steps.iter().flat_map(|step| &step.blocks).find(|block| block.id == id).unwrap();
            if case["choice"].as_bool().unwrap() {
                assert_eq!(block.kind, "single");
                assert!(block.label.contains(label));
                assert_eq!(block.required, Some(true));
                assert_eq!(block.default.as_ref().and_then(|value| value.as_str()), Some(""));
                assert_eq!(semio_framework_artifact_playbook_playbook::default_value_for_block(block).as_str(), Some(""));
                let options = block.options.as_ref().unwrap();
                for (option, expected) in options.iter().zip(fixture["options"].as_array().unwrap()) {
                    assert_eq!(option.value, expected["value"].as_str().unwrap());
                    assert_eq!(option.label, expected[locale].as_str().unwrap());
                }
                assert_eq!(options.len(), fixture["options"].as_array().unwrap().len());
            } else {
                assert_ne!(block.kind, "single");
                if schema == "text" { assert_eq!(block.kind, "text"); }
            }
        }
        host.retire_cold();
    }
}
