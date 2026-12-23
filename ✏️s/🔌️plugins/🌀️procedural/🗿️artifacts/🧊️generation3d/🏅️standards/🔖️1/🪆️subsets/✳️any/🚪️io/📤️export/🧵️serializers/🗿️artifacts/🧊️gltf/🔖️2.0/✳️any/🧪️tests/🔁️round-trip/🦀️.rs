//! 🧊️ gltf round trip — the committed unit cube out as glTF 2.0 JSON and back.
//!
//! glTF is the only lane whose geometry lives in a BINARY buffer rather than in the text, so the
//! byte-level assertion is about the container: valid JSON, an `asset.version` of `"2.0"`, and a
//! buffer that actually carries a `data:` uri — a `.gltf` whose buffer never got embedded parses
//! fine and renders nothing, which is precisely the failure the old placeholder could not show.
//!
//! Import plants owned polygon data on the existing editable mesh constructor.

use crate::{assert_is_unit_cube, assert_oracle_agrees_on_unit_cube, project, assert_imported_polygon_is_unit_cube, unit_cube_semio_mesh};
use semio_s_artifact_procedural_3d_io_export::serializers::artifacts::gltf::v2_0::any as export;
use semio_s_artifact_procedural_3d_io_import::deserializers::artifacts::gltf::v2_0::any as import;

fn exported() -> Vec<u8> {
    export::serialize_mesh_bytes(&unit_cube_semio_mesh()).expect("the unit cube exports as gltf")
}

#[test]
fn gltf_export_writes_a_real_gltf_2_0_document_not_the_artifact_dsl() {
    let bytes = exported();
    let text = std::str::from_utf8(&bytes).expect("gltf json is utf-8");
    let document: serde_json::Value = serde_json::from_str(text).expect("gltf export is valid json");
    assert_eq!(document["asset"]["version"].as_str(), Some("2.0"), "the asset declares glTF 2.0");
    assert_eq!(document["meshes"].as_array().map(Vec::len), Some(1), "one mesh, the merged preview");
    let uri = document["buffers"][0]["uri"].as_str().expect("the geometry buffer is embedded");
    assert!(uri.starts_with("data:application/octet-stream;base64,"), "a .gltf has no binary chunk, so the buffer must be a data uri");
    assert!(!text.contains("semio procedural"), "the pre-ticket bug emitted this artifact's own DSL text under a .gltf name");
}

#[test]
fn gltf_round_trip_preserves_the_unit_cube_including_its_shared_vertex_pool() {
    let bytes = exported();
    let back = import::mesh_from_bytes(&bytes).expect("our own gltf bytes re-import");
    let projection = project(&back);
    assert_eq!(projection.vertex_count, 8, "gltf keeps the indexed vertex pool");
    assert_is_unit_cube("gltf", &projection);
    assert_oracle_agrees_on_unit_cube("gltf", &back);
}

#[test]
fn gltf_import_plants_editable_polygon_geometry_without_losing_the_cube() {
    let document = import::deserialize_bytes(&exported()).expect("gltf imports into an editable document");
    assert_imported_polygon_is_unit_cube("gltf editable import", document);
}

#[test]
fn gltf_import_refuses_bytes_that_are_not_gltf_instead_of_returning_an_empty_document() {
    let error = import::deserialize_bytes(b"{\"not\": \"a gltf document\"}").expect_err("a json document that is not gltf must not import");
    assert!(error.to_string().contains("generation3d\u{2190}gltf"), "the error names the direction and format, got {error}");
}

#[test]
fn glb_export_is_a_binary_container_the_third_party_gltf_reader_opens_as_the_cube() {
    let bytes = export::serialize_mesh_glb_bytes(&unit_cube_semio_mesh()).expect("the unit cube exports as glb");
    assert_eq!(&bytes[..4], b"glTF", "a .glb starts with the container magic");
    let (document, buffers, _) = gltf::import_slice(&bytes).expect("the gltf crate opens our glb");
    let primitive = document.meshes().next().expect("one mesh").primitives().next().expect("one primitive");
    let reader = primitive.reader(|buffer| Some(&buffers[buffer.index()]));
    let points: Vec<_> = reader.read_positions().expect("positions").collect();
    let indices: Vec<_> = reader.read_indices().expect("indices").into_u32().collect();
    let triangles: Vec<[[f64; 3]; 3]> = indices.chunks_exact(3).map(|face| [0, 1, 2].map(|corner| points[face[corner] as usize].map(f64::from))).collect();
    let (volume, min, max) = crate::oracle_volume_and_bounds(&triangles);
    crate::assert_close("glb: volume", volume, 1.0);
    for axis in 0..3 {
        crate::assert_close("glb: min", min[axis], 0.0);
        crate::assert_close("glb: max", max[axis], 1.0);
    }
}

#[test]
fn glb_round_trip_preserves_the_unit_cube_as_editable_polygon_geometry() {
    let bytes = export::serialize_mesh_glb_bytes(&unit_cube_semio_mesh()).expect("the unit cube exports as glb");
    let document = import::deserialize_bytes(&bytes).expect("glb imports into an editable document");
    assert_imported_polygon_is_unit_cube("glb editable import", document);
}
