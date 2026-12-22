#[allow(unused_imports)]
use semio_s_artifact_bim_model_ifc_2::standards::v1::subsets::any::io::import::ifc::data::label;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::reader::{text, Doc};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_ifc_2::standards::v1::subsets::any::io::import::ifc::spatial::authoring_of;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_ifc_2::standards::v1::subsets::any::io::import::ifc::Import;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{CurtainPanelOverride, CurtainWall, CurtainWallType};
#[allow(unused_imports)]
use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};
#[allow(unused_imports)]
use std::collections::BTreeMap;
use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::testkit::framed;
use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::testkit::curtain_openings;
use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::{export_ifc2x3, export_ifc4};
use semio_s_artifact_bim_model_ifc_2::standards::v1::subsets::any::io::import::ifc::{import_ifc2x3, import_ifc4};

#[test]
fn authored_openings_of_curtain_walls_survive_the_round_trip() {
    let model = curtain_openings();
    for ifc4 in [false, true] {
        let (bytes, _) = if ifc4 { export_ifc4(&model) } else { export_ifc2x3(&model) }.expect("the model exports");
        let (back, _) = if ifc4 { import_ifc4(&bytes) } else { import_ifc2x3(&bytes) }.expect("the file imports");
        assert_eq!(back.curtain_walls, model.curtain_walls);
        assert_eq!(back.curtain_panel_overrides, model.curtain_panel_overrides);
        for id in ["curtain-void", "curtain-window", "curtain-door"] {
            let actual = back.openings.get(id).expect("the authored opening returns");
            let expected = &model.openings[id];
            assert_eq!(actual.host, expected.host);
            assert!((actual.offset - expected.offset).abs() < 1e-8);
            assert_eq!(actual.kind, expected.kind);
            assert_eq!(actual.flip_hand, expected.flip_hand);
            assert_eq!(actual.flip_facing, expected.flip_facing);
            assert_eq!(actual.sill_override, expected.sill_override);
        }
    }
}

#[test]
fn a_curtain_wall_with_its_type_and_overrides_survives_the_round_trip_exactly() {
    let model = framed();
    let (bytes, _) = export_ifc2x3(&model).expect("the model exports");
    let (back, notes) = import_ifc2x3(&bytes).expect("the file imports");
    assert!(notes.iter().all(|note| !note.contains("IFCCURTAINWALL") && !note.contains("IFCDOOR") && !note.contains("IFCMEMBER") && !note.contains("IFCPLATE")), "{notes:?}");
    assert_eq!(back.curtain_walls, model.curtain_walls);
    assert_eq!(back.curtain_wall_types, model.curtain_wall_types);
    assert_eq!(back.curtain_panel_overrides, model.curtain_panel_overrides);
}

#[test]
fn a_foreign_curtain_wall_without_the_authored_record_is_reported_not_imported() {
    let (bytes, _) = export_ifc2x3(&framed()).expect("the model exports");
    let text = String::from_utf8(bytes).expect("a text file").replace("'CurtainWall'", "'Facade'");
    let (back, notes) = import_ifc2x3(text.as_bytes()).expect("the file imports");
    assert!(back.curtain_walls.is_empty() && back.curtain_panel_overrides.is_empty());
    assert!(notes.iter().any(|note| note.contains("IFCCURTAINWALL") && note.contains("no authored curtain wall record")), "{notes:?}");
}

#[test]
fn a_curtain_wall_outside_a_storey_is_skipped() {
    let mut model = framed();
    model.curtain_walls.get_mut("cw-1").expect("the wall").storey = "st-ghost".into();
    let exported = export_ifc2x3(&model).expect("the model exports").0;
    let (back, _) = import_ifc2x3(&exported).expect("the file imports");
    assert!(back.curtain_walls.is_empty());
}
