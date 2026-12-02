use super::*;
use semio_plugin::ArtifactEditor;

#[test]
fn owned_demo_round_trips_through_the_editor_codec() {
    let snapshot = crate::editor::Ifc4x3AnyEditor::decode_natural_file(EXCHANGE_TEXT.as_bytes()).expect("IFC4x3 demo parses");
    assert_eq!(snapshot.schema, semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::STDIO_IFC_DOCUMENT_SCHEMA);
    assert!(snapshot.entities.iter().any(|entity| entity.name == "IFCWALL"));
    assert!(snapshot.entities.iter().any(|entity| entity.name == "IFCEXTRUDEDAREASOLID"));
    let output = crate::editor::Ifc4x3AnyEditor::encode_natural_file(&snapshot).expect("IFC4x3 demo encodes");
    assert_eq!(crate::editor::Ifc4x3AnyEditor::decode_natural_file(&output).expect("IFC4x3 demo reopens"), snapshot);
    assert!(crate::editor::Ifc4x3AnyEditor::examples().iter().any(|example| example.id() == ID));
    assert_eq!(source().document_json(), semio_framework_pack_json::to_json_string(&snapshot));
}
