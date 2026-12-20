use semio_plugin::{ArtifactEditor, ArtifactOwnedToolJobFactory};
use semio_s_artifact_procedural_2d_svg_publication::pages;
use super::super::{create_generation2d_app, Generation2dBoundedCommandJobFactory, Generation2dPlayApp, GENERATION2D_BOUNDED_TOOL_IDS, GENERATION2D_DOCUMENT_IO_TOOL_IDS};

fn contract() -> serde_json::Value {
    serde_json::from_str(include_str!("🔣️.json")).unwrap()
}

#[test]
fn svg_export_command_is_the_registered_retained_download() {
    let contract = contract();
    let app = create_generation2d_app();
    let command = app.commands.iter().map(|command| serde_json::to_value(command).unwrap()).find(|command| command["id"] == contract["command"]).expect("registered export command");
    let format = command["args"].as_array().unwrap().iter().find(|arg| arg["id"] == "format").expect("format argument");
    assert_eq!(format["default"], contract["format"]);
    assert_eq!(format["required"], true);
    for language in ["en", "de"] {
        assert!(command["label"].to_string().contains(contract["labels"][language].as_str().unwrap()));
    }
    assert!(app.keybindings.iter().any(|binding| serde_json::to_value(binding).unwrap().to_string().contains(contract["chord"].as_str().unwrap()) && serde_json::to_value(binding).unwrap().to_string().contains("exportDocument")));
}

#[test]
fn svg_export_rides_the_bounded_retained_route_without_a_media_port() {
    let contract = contract();
    let tool = contract["command"].as_str().unwrap();
    assert_eq!(GENERATION2D_DOCUMENT_IO_TOOL_IDS, &[tool]);
    assert!(GENERATION2D_BOUNDED_TOOL_IDS.contains(&tool));
    let row = Generation2dBoundedCommandJobFactory::PUBLICATION_CONTRACTS.iter().find(|row| row.tool_id == tool).expect("publication contract row");
    assert_eq!(format!("{:?}", row.lanes), format!("[{}]", contract["publicationLanes"][0].as_str().unwrap()));
    assert!(<Generation2dPlayApp as ArtifactEditor>::bounded_first_step_tool_proofs().iter().any(|proof| proof.tool_id() == tool));
    assert!(create_generation2d_app().io.ports.iter().all(|port| port.media_type != pages::MEDIA || port.id != "drawing:svg"));
}

#[test]
fn svg_format_row_matches_the_stdio_descriptor() {
    let contract = contract();
    assert_eq!(pages::FORMAT_ID, contract["format"]);
    assert_eq!(pages::KIND, contract["formatKind"]);
    assert_eq!(pages::MIME, contract["mediaType"]);
    assert_eq!(pages::FILENAME, contract["filename"]);
}
