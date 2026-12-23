use semio_plugin::{ArtifactEditor, ArtifactOwnedToolJobFactory};
use semio_s_artifact_procedural_2d_svg_publication::formats::EXPORT_FORMATS;
use super::super::{create_generation2d_app, Generation2dBoundedCommandJobFactory, Generation2dPlayApp, GENERATION2D_BOUNDED_TOOL_IDS, GENERATION2D_DOCUMENT_IO_TOOL_IDS};

fn contract() -> serde_json::Value {
    serde_json::from_str(include_str!("🔣️.json")).unwrap()
}

#[test]
fn export_command_offers_exactly_the_contract_formats() {
    let contract = contract();
    let app = create_generation2d_app();
    let command = app.commands.iter().map(|command| serde_json::to_value(command).unwrap()).find(|command| command["id"] == contract["command"]).expect("registered export command");
    let argument = command["args"].as_array().unwrap().iter().find(|arg| arg["id"] == "format").expect("format argument");
    assert_eq!(argument["default"], contract["default"]);
    assert_eq!(argument["required"], true);
    let formats = contract["formats"].as_array().unwrap();
    assert_eq!(EXPORT_FORMATS.len(), formats.len());
    for (row, format) in EXPORT_FORMATS.iter().zip(formats) {
        assert_eq!([row.id, row.kind, row.mime, row.filename], [&format["id"], &format["kind"], &format["mediaType"], &format["filename"]].map(|value| value.as_str().unwrap()));
        for (label, language) in row.label.iter().zip(["en", "de"]) {
            assert_eq!(*label, format["labels"][language].as_str().unwrap());
            assert!(argument.to_string().contains(label));
        }
    }
    for language in ["en", "de"] {
        assert!(command["label"].to_string().contains(contract["labels"][language].as_str().unwrap()));
    }
    assert!(app.keybindings.iter().any(|binding| serde_json::to_value(binding).unwrap().to_string().contains(contract["chord"].as_str().unwrap()) && serde_json::to_value(binding).unwrap().to_string().contains("exportDocument")));
}

#[test]
fn export_rides_the_bounded_retained_route_without_a_media_port() {
    let contract = contract();
    let tool = contract["command"].as_str().unwrap();
    assert_eq!(GENERATION2D_DOCUMENT_IO_TOOL_IDS, &[tool]);
    assert!(GENERATION2D_BOUNDED_TOOL_IDS.contains(&tool));
    let row = Generation2dBoundedCommandJobFactory::PUBLICATION_CONTRACTS.iter().find(|row| row.tool_id == tool).expect("publication contract row");
    assert_eq!(format!("{:?}", row.lanes), format!("[{}]", contract["publicationLanes"][0].as_str().unwrap()));
    assert!(<Generation2dPlayApp as ArtifactEditor>::bounded_first_step_tool_proofs().iter().any(|proof| proof.tool_id() == tool));
}
