//! 🛬️ A dropped image goes to `importPngFile`: the app declares the framework's file drop port beside the clipboard one.

use semio_s_artifact_raster_raster_editor::create_raster_app;

#[test]
fn a_dropped_image_becomes_a_layer_through_the_import_command() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🎮️commands/📥️import-png/🧪️tests/drop.json")).expect("fixture");
    let app = create_raster_app();
    for file in fixture["files"].as_array().expect("files") {
        let port = app.file_drop_port(file["name"].as_str().expect("name"), file["mime"].as_str().expect("mime"));
        assert_eq!(port.is_some(), file["taken"].as_bool().expect("taken"), "{file}");
        if let Some(port) = port {
            assert_eq!(port.action, fixture["action"].as_str().expect("action"));
            assert_eq!(u64::from(port.maximum_bytes), fixture["maximumBytes"].as_u64().expect("limit"));
        }
    }
    let command = app.commands.iter().chain(app.modes.iter().flat_map(|mode| &mode.commands)).find(|command| command.id == "importPngFile").expect("command");
    assert_eq!(command.args.iter().map(|arg| arg.id.as_str()).collect::<Vec<_>>(), ["clipboardMedia", "clipboardMediaBytes", "fileDrop", "fileDropBytes", "pictureMaximumPixels", "picturePeakBytesPerPixel", "vectorPicture"]);
    assert!(matches!(&command.args.iter().find(|arg| arg.id == "vectorPicture").unwrap().schema, semio_plugin::ArgSchema::Boolean));
}
