use super::neural::ColdRetire;
use super::*;

#[test]
fn a_function_node_takes_its_ports_from_its_mode() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("function port fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("case name");
        let tree: Tree = semio_framework_pack_json::from_json_str(&case["tree"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("case tree");
        let params: Dictionary = semio_framework_pack_json::from_json_str(&case["params"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("case params");
        let expected = |key: &str| case[key].as_array().expect("port names").iter().map(|port| port.as_str().expect("port name").to_string()).collect::<Vec<_>>();
        let (inputs, outputs) = call_port_names("function", function_mode(&params), &tree);
        assert_eq!(inputs, expected("inputs"), "{name}");
        assert_eq!(outputs, expected("outputs"), "{name}");
        let (input_ports, output_ports) = cluster_io_layout("cluster", "Cluster", &tree, &params, &[]);
        assert_eq!(input_ports.iter().map(|port| port.id.clone()).collect::<Vec<_>>(), expected("inputs"), "{name}");
        assert_eq!(output_ports.iter().map(|port| port.id.clone()).collect::<Vec<_>>(), expected("outputs"), "{name}");
        ColdRetire::retire_cold(params);
        ColdRetire::retire_cold(tree);
    }
}
