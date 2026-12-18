use semio_plugin::retained_command::__action_bus::{ToolFactoryKey, ToolJobFactory};
use super::SvgFileFactory;

#[test]
fn svg_file_command_addresses_the_checked_output() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let app = super::super::create_generation2d_app();
    let command = app.commands.iter().map(|command| serde_json::to_value(command).unwrap()).find(|command| command["id"] == contract["command"]).expect("registered SVG command");
    let port = app.io.ports.iter().map(|port| serde_json::to_value(port).unwrap()).find(|port| port["id"] == contract["outputPort"]).expect("registered SVG port");
    assert_eq!(command["id"], contract["command"]);
    assert_eq!(command["inPalette"], true);
    for key in ["outputPort", "formatKind", "mediaType", "filename"] {
        let argument = command["args"].as_array().unwrap().iter().find(|arg| arg["id"] == key).unwrap();
        assert_eq!(argument["default"], contract[key]);
    }
    assert_eq!(port["id"], contract["outputPort"]);
    assert_eq!(port["kindId"], contract["formatKind"]);
    assert_eq!(port["direction"], "out");
    let factory = SvgFileFactory::new("generation2d-fixture");
    let expected_key = ToolFactoryKey::new("generation2d-fixture", format!("export-media:{}", contract["outputPort"].as_str().unwrap()));
    assert_eq!(factory.keys(), &[expected_key]);
    let rendered = command["label"].to_string();
    for language in ["en", "de"] {
        assert!(rendered.contains(contract["labels"][language].as_str().unwrap()));
    }
}
