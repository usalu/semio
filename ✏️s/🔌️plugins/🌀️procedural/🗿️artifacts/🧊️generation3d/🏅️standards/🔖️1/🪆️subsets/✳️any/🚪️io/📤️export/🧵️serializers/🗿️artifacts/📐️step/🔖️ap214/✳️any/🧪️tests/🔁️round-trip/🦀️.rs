//! 📐️ step round trip: the committed cube out as a faceted solid parsed by the third-party `ruststep` crate and back through the import leaf, plus the open, two-part and millimetre cases.

use crate::{assert_imported_polygon_is_unit_cube, unit_cube_mesh_data, unit_cube_semio_mesh, CAD_EXCHANGE_JSON};
use semio_s_artifact_procedural_3d_io::document_io;
use semio_s_artifact_procedural_3d_io_export::serializers::artifacts::step::v_ap214::any as export;
use semio_s_artifact_procedural_3d_io_import::deserializers::artifacts::step::v_ap214::any as import;

fn records(bytes: &[u8], name: &str) -> usize {
    let exchange: ruststep::ast::Exchange = std::str::from_utf8(bytes).expect("utf8").parse().expect("ruststep reads our exchange");
    exchange.data.iter().flat_map(|section| &section.entities).filter(|entity| matches!(entity, ruststep::ast::EntityInstance::Simple { record, .. } if record.name == name)).count()
}

fn fixture() -> serde_json::Value {
    serde_json::from_str::<serde_json::Value>(CAD_EXCHANGE_JSON).expect("fixture")["step"].clone()
}

#[test]
fn step_export_is_one_faceted_solid_and_round_trips_as_the_cube() {
    let bytes = export::serialize_mesh_bytes(&unit_cube_semio_mesh()).expect("the unit cube exports as step");
    assert_eq!(records(&bytes, "MANIFOLD_SOLID_BREP"), 1);
    assert_eq!(records(&bytes, "ADVANCED_FACE"), 12);
    let mesh = import::mesh_from_bytes(&bytes).expect("our step re-imports");
    assert_eq!(crate::triangles_of(&mesh).len(), 12);
    crate::assert_oracle_agrees_on_unit_cube("step", &mesh);
    assert_imported_polygon_is_unit_cube("step", import::deserialize_bytes(&bytes).expect("our step imports into a document"));
}

#[test]
fn step_coordinates_follow_the_declared_length_unit() {
    let fixture = fixture();
    let metres = String::from_utf8(export::serialize_mesh_bytes(&unit_cube_semio_mesh()).expect("export")).expect("utf8");
    let millimetres = metres.replace(fixture["metreUnit"].as_str().expect("unit"), fixture["millimetreUnit"].as_str().expect("unit"));
    assert_ne!(metres, millimetres, "the export declares metres");
    let mesh = import::mesh_from_bytes(millimetres.as_bytes()).expect("millimetre file imports");
    let largest = crate::triangles_of(&mesh).iter().flatten().flatten().fold(0.0_f64, |largest, value| largest.max(value.abs()));
    assert!((largest - 0.001).abs() < 1.0e-9, "{largest}");
}

#[test]
fn every_disjoint_part_stays_its_own_solid() {
    let offset = fixture()["secondPartOffset"].as_f64().expect("offset") as f32;
    let mut second = unit_cube_mesh_data();
    second.positions.iter_mut().step_by(3).for_each(|x| *x += offset);
    let meshes = [unit_cube_mesh_data(), second];
    let export = document_io::export_prepared_geometry(&meshes, "step").expect("two solids export");
    assert_eq!(export.filename, "generation3d.step");
    assert_eq!(records(export.data.as_bytes(), "MANIFOLD_SOLID_BREP"), 2);
    let mesh = import::mesh_from_bytes(export.data.as_bytes()).expect("both solids re-import");
    let triangles = crate::triangles_of(&mesh);
    assert_eq!(triangles.len(), 24);
    let (volume, _, max) = crate::oracle_volume_and_bounds(&triangles);
    crate::assert_close("two cubes: volume", volume, 2.0);
    crate::assert_close("two cubes: extent", max[0], 1.0 + f64::from(offset));
}

#[test]
fn an_open_surface_is_refused_and_diagnosed_instead_of_written() {
    let mut open = unit_cube_mesh_data();
    open.indices.truncate(fixture()["openTriangles"].as_u64().expect("count") as usize * 3);
    let meshes = [open];
    let error = document_io::export_prepared_geometry(&meshes, "step").expect_err("an open surface cannot be a solid").to_string();
    assert!(error.contains("open"), "{error}");
    assert!(document_io::format_diagnostics(&meshes, "step").iter().any(|diagnostic| diagnostic.code == "open-surface"));
    assert!(!document_io::format_diagnostics(&[unit_cube_mesh_data()], "step").iter().any(|diagnostic| diagnostic.code == "open-surface"));
}
