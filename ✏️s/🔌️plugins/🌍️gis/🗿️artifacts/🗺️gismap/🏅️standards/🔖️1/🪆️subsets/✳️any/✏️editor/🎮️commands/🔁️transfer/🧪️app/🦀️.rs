//! 🛬️ The GIS editor routes dropped files to the matching transfer command.

/// 🛬️ The declared app hands each dropped file of the shared fixture to the command the TypeScript shell picks.
#[test]
fn every_dropped_file_goes_to_the_import_command_of_its_format() {
    let drop: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🛬️file-drop.json")).expect("drop fixture");
    let app = crate::editor::gis2d::create_gis2d_app();
    for file in drop["files"].as_array().expect("files") {
        let port = app.file_drop_port(file["name"].as_str().expect("name"), "");
        assert_eq!(port.as_ref().map(|port| port.action.as_str()), file["command"].as_str(), "{}", file["name"]);
        assert!(port.is_none_or(|port| port.read_as == "dataUrl"));
    }
}

