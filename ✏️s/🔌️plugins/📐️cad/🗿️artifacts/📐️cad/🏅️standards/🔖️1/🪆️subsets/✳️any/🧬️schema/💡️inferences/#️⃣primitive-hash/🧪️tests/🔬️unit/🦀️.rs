use super::*;
use semio_framework_value::DslValue;
use semio_s_artifact_cad_cad_model::geometry::parse_geometry;

fn fixture() -> DslValue {
    let root = semio_framework_pack_json::parse(include_str!("../../../../../🧪️tests/🧫️fixtures/🔗️linked-editing/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture");
    semio_framework_pack_json::to_dsl_value(&root)
}

fn shape() -> CadGeometry {
    parse_geometry(fixture().get("shape"))
}

#[test]
fn fnv_matches_published_128_bit_vectors() {
    assert_eq!(fnv1a_128_hex(""), "6c62272e07bb014262b821756295c58d");
    assert_eq!(fnv1a_128_hex("a"), "d228cb696f1a8caf78912b704e4a8964");
    assert_eq!(fnv1a_128_hex("foobar"), "343e1662793c64bf6f0d3597ba446f18");
}

#[test]
fn every_primitive_of_the_box_is_hashed() {
    let hashes = primitive_hashes(&shape());
    assert_eq!((hashes.vertices.len(), hashes.edges.len(), hashes.wires.len(), hashes.faces.len(), hashes.shells.len(), hashes.solids.len()), (8, 12, 6, 6, 1, 1));
    assert_eq!(hashes.lookup("face-top").map(|(kind, _)| kind), Some(CadPrimitiveKind::Face));
}

#[test]
fn hash_ignores_ids_and_follows_content() {
    let geometry = shape();
    let copy = crate::linked_edit::transfer_primitives(&geometry, &["face-south".to_string(), "face-east".to_string()], "copy:");
    let (original, copied) = (primitive_hashes(&geometry), primitive_hashes(&copy));
    assert_eq!(original.faces["face-south"], copied.faces["copy:face-south"]);
    assert_eq!(original.edges["ev1"], copied.edges["copy:ev1"]);
    assert_ne!(original.faces["face-south"], original.faces["face-east"]);
}

#[test]
fn hash_is_derived_from_children_up_to_the_solid() {
    let mut geometry = shape();
    let before = primitive_hashes(&geometry);
    geometry.vertices.iter_mut().find(|vertex| vertex.id == "v100").expect("vertex").position[0] += 1.0;
    let after = primitive_hashes(&geometry);
    assert_ne!(before.vertices["v100"], after.vertices["v100"]);
    assert_ne!(before.edges["eb0"], after.edges["eb0"]);
    assert_ne!(before.wires["wire-south"], after.wires["wire-south"]);
    assert_ne!(before.shells["shell-box"], after.shells["shell-box"]);
    assert_ne!(before.solids["solid-box"], after.solids["solid-box"]);
    assert_eq!(before.vertices["v000"], after.vertices["v000"]);
    assert_eq!(before.edges["eb3"], after.edges["eb3"]);
    assert_eq!(before.wires["wire-west"], after.wires["wire-west"]);
}

#[test]
fn shell_hash_is_independent_of_face_order_and_sub_tick_noise() {
    let mut geometry = shape();
    let before = primitive_hashes(&geometry);
    geometry.shells[0].face_ids.reverse();
    geometry.vertices[0].position[1] += 1e-12;
    assert_eq!(before, primitive_hashes(&geometry));
}

#[test]
fn vertex_ids_of_a_face_are_its_four_corners() {
    assert_eq!(primitive_vertex_ids(&shape(), "face-south"), Some(vec!["v000".to_string(), "v001".to_string(), "v100".to_string(), "v101".to_string()]));
    assert_eq!(primitive_vertex_ids(&shape(), "missing"), None);
}

#[test]
fn hashes_match_the_language_agnostic_vectors() {
    let hashes = primitive_hashes(&shape());
    for (id, wanted) in fixture().get("hashVectors").and_then(DslValue::as_object).expect("vectors") {
        assert_eq!(hashes.lookup(id).map(|(_, hash)| hash), wanted.as_str(), "{id}");
    }
}
