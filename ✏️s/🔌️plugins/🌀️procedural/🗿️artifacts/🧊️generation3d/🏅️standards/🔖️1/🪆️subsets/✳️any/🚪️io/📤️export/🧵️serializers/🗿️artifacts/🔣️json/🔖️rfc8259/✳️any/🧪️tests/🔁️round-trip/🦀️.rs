//! 🔣️ json round trip: an imported cube document out as JSON, read by `serde_json`, and back through the import leaf.

use crate::retire_document;
use semio_s_artifact_procedural_3d_io::document_io;
use semio_s_artifact_procedural_3d_mesh_bridge as mesh_bridge;

#[test]
fn json_export_is_read_by_serde_json_and_round_trips_the_whole_document() {
    let document = mesh_bridge::import_mesh_data(&crate::unit_cube_mesh_data()).expect("a cube document");
    let expected = semio_framework_value::ToValue::to_value(&document);
    let export = document_io::export_document(&document, "json").expect("json export");
    retire_document(document);
    assert_eq!(export.filename, "generation3d.json");
    let independent: serde_json::Value = serde_json::from_str(&export.data).expect("serde_json reads our export");
    assert_eq!(independent["hostSnapshot"]["widgets"].as_array().expect("widgets").len(), 3);
    let back = document_io::import_document(&export.filename, &export.data).expect("our json re-imports");
    let actual = semio_framework_value::ToValue::to_value(&back);
    retire_document(back);
    assert_eq!(actual, expected);
}
