//! 🖋️ dxf round trip: the committed cube out as `3DFACE`s read by the third-party `dxf` crate, back through the import leaf, and a hand-written drawing with a surface and a line.

use crate::{assert_imported_polygon_is_unit_cube, unit_cube_semio_mesh, CAD_EXCHANGE_JSON};
use semio_s_artifact_procedural_3d_io::document_io;
use semio_s_artifact_procedural_3d_io_export::serializers::artifacts::dxf::v_r12::any as export;
use semio_s_artifact_procedural_3d_io_import::deserializers::artifacts::dxf::v_r12::any as import;

#[test]
fn dxf_export_is_twelve_faces_the_third_party_reader_measures_as_the_cube() {
    let bytes = export::serialize_mesh_bytes(&unit_cube_semio_mesh()).expect("the unit cube exports as dxf");
    let drawing = dxf::Drawing::load(&mut std::io::Cursor::new(&bytes)).expect("the dxf crate reads our drawing");
    let triangles: Vec<[[f64; 3]; 3]> = drawing
        .entities()
        .filter_map(|entity| match &entity.specific {
            dxf::entities::EntityType::Face3D(face) => Some([&face.first_corner, &face.second_corner, &face.third_corner].map(|point| [point.x, point.y, point.z])),
            _ => None,
        })
        .collect();
    assert_eq!(triangles.len(), 12);
    let (volume, min, max) = crate::oracle_volume_and_bounds(&triangles);
    crate::assert_close("dxf: volume", volume, 1.0);
    for axis in 0..3 {
        crate::assert_close("dxf: min", min[axis], 0.0);
        crate::assert_close("dxf: max", max[axis], 1.0);
    }
    assert_imported_polygon_is_unit_cube("dxf", import::deserialize_bytes(&bytes).expect("our dxf re-imports"));
}

#[test]
fn dxf_import_reports_the_entities_without_a_surface_in_both_languages() {
    let fixture: serde_json::Value = serde_json::from_str(CAD_EXCHANGE_JSON).expect("fixture");
    let case = &fixture["dxf"];
    let bytes = case["text"].as_str().expect("drawing").as_bytes();
    let drawing = dxf::Drawing::load(&mut std::io::Cursor::new(bytes)).expect("the dxf crate reads the fixture");
    assert_eq!(drawing.entities().count(), 2);
    assert_eq!(crate::triangles_of(&import::mesh_from_bytes(bytes).expect("the face imports")).len() as u64, case["triangles"].as_u64().expect("triangles"));
    let skipped: Vec<(String, usize)> = case["skipped"].as_array().expect("skipped").iter().map(|row| (row[0].as_str().expect("kind").to_string(), row[1].as_u64().expect("count") as usize)).collect();
    assert_eq!(import::skipped_entities(bytes).expect("the fixture parses"), skipped);
    let diagnostics = document_io::import_diagnostics("dxf", bytes).expect("diagnostics");
    assert_eq!(diagnostics.len(), 1);
    for (locale, language) in [(semio_ui_locale::Locale::En, "en"), (semio_ui_locale::Locale::De, "de")] {
        assert_eq!(diagnostics[0].label.resolve(semio_ui_locale::Terminology::Native, locale).to_string(), case["notice"][language].as_str().expect("notice"));
    }
}

#[test]
fn a_drawing_without_any_surface_is_refused_and_names_what_it_holds() {
    let text = "0\nSECTION\n2\nENTITIES\n0\nLINE\n8\n0\n10\n0\n20\n0\n30\n0\n11\n1\n21\n1\n31\n0\n0\nENDSEC\n0\nEOF\n";
    let error = import::deserialize_bytes(text.as_bytes()).err().expect("no surface, no document").to_string();
    assert!(error.contains("1 LINE"), "{error}");
}
