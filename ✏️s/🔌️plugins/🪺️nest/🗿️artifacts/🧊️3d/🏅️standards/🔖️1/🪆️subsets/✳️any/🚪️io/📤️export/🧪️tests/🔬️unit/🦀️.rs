//! 🧪️ The exports of the fixture document are its committed goldens, which the three.js and CPython oracles read independently.

use super::*;
use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};

const FIXTURE: &str = include_str!("../🧫️fixtures/🔣️.json");

fn fixture() -> (Nest3dSnapshot, serde_json::Value) {
    let value: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    (from_json_str(&value["document"].to_string(), JsonMemberPolicy::Reject).unwrap(), value["golden"].clone())
}

#[test]
fn every_text_export_matches_its_golden() {
    let (document, golden) = fixture();
    document.validate().unwrap();
    for (name, actual) in [
        ("obj", obj::serialize(&document).unwrap()),
        ("stl", stl::serialize_ascii(&document).unwrap()),
        ("csvEn", csv::serialize(&document, Locale::En).unwrap()),
        ("csvDe", csv::serialize(&document, Locale::De).unwrap()),
        ("json", json::serialize(&document).unwrap()),
        ("textEn", txt::serialize(&document, Locale::En).unwrap()),
        ("textDe", txt::serialize(&document, Locale::De).unwrap()),
    ] {
        assert_eq!(golden[name], actual, "{name}");
    }
}

#[test]
fn binary_exports_carry_the_whole_layout() {
    let (document, _) = fixture();
    let stl = stl::serialize(&document).unwrap();
    assert_eq!(stl.len(), 84 + 50 * 40);
    assert!(threemf::serialize(&document).unwrap().starts_with(b"PK\x03\x04"));
}

#[test]
fn a_dangling_or_unloaded_document_is_refused() {
    let (mut document, _) = fixture();
    document.placements[0].container_copy = 9;
    assert_eq!(obj::serialize(&document), Err(ExportError::Dangling { part_id: "block".into(), copy: 0 }));
    document.placements.clear();
    document.parts[0].quantity = u32::MAX;
    assert_eq!(report(&document).map(|_| ()), Err(ExportError::Codec(CodecError::TooLarge)));
}

#[test]
fn subset_report_uses_engine_volume_only_for_valid_layouts() {
    let (mut document, _) = fixture();
    let case: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️subset.json")).unwrap();
    document.placements.truncate(1);
    document.rules.objective = crate::schema::snapshot::Objective3d::SubsetSum;
    document.rules.target_volume = case["target"].as_f64();
    document.placements[0].pose.x = case["inside"]["x"].as_f64().unwrap();
    let result = report(&document).unwrap();
    let summary = result.subset_volume.unwrap();
    assert!((summary.packed - case["inside"]["packed"].as_f64().unwrap()).abs() < 1e-8);
    assert_eq!(summary.target, case["target"].as_f64().unwrap());
    let json: serde_json::Value = serde_json::from_str(&json::serialize(&document).unwrap()).unwrap();
    assert_eq!(json["subsetVolume"]["packed"], case["inside"]["packed"]);
    assert_eq!(json["subsetVolume"]["target"], case["target"]);
    assert!(txt::serialize(&document, Locale::En).unwrap().contains("6000.00 / 7000.00 mm³"));
    assert!(txt::serialize(&document, Locale::De).unwrap().contains("6000,00 / 7000,00 mm³"));
    document.placements[0].pose.x = case["outside"]["x"].as_f64().unwrap();
    assert!(report(&document).unwrap().subset_volume.is_none());
}

#[test]
fn mesh_children_export_in_their_authored_frame_and_refuse_absent_sources() {
    let value: serde_json::Value = serde_json::from_str(include_str!("../../../../🧬️schema/📸️snapshot/🧫️mesh-child.json")).unwrap();
    let snapshot: crate::schema::snapshot::SemioMeshSnapshot = from_json_str(&value["snapshot"].to_string(), JsonMemberPolicy::Reject).unwrap();
    let mut shape: Shape3d = from_json_str(r#"{"kind":"meshChild","child":{"childId":"mesh","target":{"artifactId":"mesh","dialect":{"artifactKind":"s.stdio.semio","standard":"v1","subset":"mesh"}}}}"#, JsonMemberPolicy::Reject).unwrap();
    let mut part = Part3d { shape: shape.clone(), ..Part3d::default() };
    assert!(matches!(part_mesh(&part), Err(ExportError::MeshChild { reason: MeshChildGeometryError::Absent, .. })));
    if let Shape3d::MeshChild { child } = &mut shape { child.set_local_owner(std::sync::Arc::new(snapshot)); }
    part.shape = shape;
    let mesh = part_mesh(&part).unwrap();
    assert_eq!(bounds(&mesh.positions), ([1.0, 2.0, 3.0], [3.0, 5.0, 7.0]));
    assert_eq!(mesh.indices.len(), 12);
    assert!((volume_and_centroid(&mesh).0 - value["volume"].as_f64().unwrap()).abs() < 1e-9);
}

#[test]
fn inline_target_mesh_extent_uses_anchored_scale() {
    let positions = vec![1.0, 2.0, 3.0, 3.0, 2.0, 3.0, 1.0, 5.0, 3.0, 1.0, 2.0, 7.0];
    let indices = vec![0, 2, 1, 0, 1, 3, 0, 3, 2, 1, 2, 3];
    let source_id = crate::schema::snapshot::mesh_source_id(&positions, &indices);
    let container = Container3d { id: "scaled".into(), shape: ContainerShape3d::Mesh { positions, indices, source_id, scale: [2.0, 3.0, 0.5] }, ..Container3d::default() };
    assert_eq!(container_extent(&container).unwrap(), (1.0, 5.0, 12.0));
}

#[test]
fn scaled_bounds_match_full_mesh_without_allocating_vertices() {
    let positions = [1.0, 2.0, 3.0, 3.0, 2.0, 3.0, 1.0, 5.0, 3.0, 1.0, 2.0, 7.0];
    for scale in [[2.0, 3.0, 0.5], [1.0; 3], [0.25, 2.0, 1.0]] {
        let transformed = scaled_mesh_positions(&positions, scale).unwrap();
        assert_eq!(scaled_mesh_bounds(&positions, scale), Some(bounds(&transformed)));
    }
    let extreme = [-1e308, 0.0, 0.0, 1e308, 1.0, 1.0];
    assert_eq!(scaled_mesh_bounds(&extreme, [1.0; 3]), Some(bounds(&extreme)));
    assert!(scaled_mesh_bounds(&extreme, [2.0, 1.0, 1.0]).is_none());
    assert!(scaled_mesh_bounds(&positions, [0.0, 1.0, 1.0]).is_none());
}
