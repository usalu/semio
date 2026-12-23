use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};
use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::{export_ifc2x3, export_ifc4};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_energy_model_snapshot::EnergyModelSnapshot;

fn room() -> ModelSnapshot {
    from_json_str(include_str!("../../../../../../../🧫️fixtures/🏠️room.bim.json"), JsonMemberPolicy::Reject).expect("the room case decodes")
}

fn zones(snapshot: &EnergyModelSnapshot) -> usize {
    let json = semio_framework_pack_json::to_json_string(snapshot);
    let tree: serde_json::Value = serde_json::from_str(&json).expect("the snapshot is JSON to a third-party reader");
    tree["model"]["zones"].as_array().map_or(0, Vec::len)
}

#[test]
fn a_room_building_in_either_ifc_schema_becomes_a_zoned_energy_model() {
    for bytes in [export_ifc2x3(&room()).expect("2x3 export").0, export_ifc4(&room()).expect("4 export").0] {
        let spaces = String::from_utf8_lossy(&bytes).matches("IFCSPACE(").count();
        let import = super::deserialize_bytes(&bytes).expect("the file becomes an energy model");
        assert_eq!(zones(&import.snapshot), spaces);
    }
}

#[test]
fn a_file_without_an_ifc_schema_is_refused() {
    let error = super::deserialize_bytes(b"ISO-10303-21;").unwrap_err();
    assert_eq!(error.code, "energy.ifc.schema");
    assert!(error.de.contains("IFC"));
}
