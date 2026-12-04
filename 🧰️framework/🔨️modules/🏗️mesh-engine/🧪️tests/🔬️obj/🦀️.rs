//! 🗽️ OBJ codec laws exercised through the public Mesh Engine API.
use semio_framework_mesh_engine::MeshData;
use semio_framework_mesh_engine::io::{MeshExporter, MeshImporter, ObjExporter, ObjImporter, text::mesh_from_obj};

#[path = "../🧰️support/🦀️.rs"]
mod test_inputs;
use test_inputs::{assert_positions_close, tetra_mesh_fixture};

#[test]
fn obj_face_normals_follow_each_corner_independently_of_position() {
 let rows:serde_json::Value=serde_json::from_str(test_inputs::text("🚪️io/📝️text/🧪️tests/🧬️ownership/🔣️obj-normals.json")).unwrap();
 for row in rows.as_array().unwrap(){
  let mesh=mesh_from_obj(row["text"].as_str().unwrap()).unwrap();
  let expand=|values:&[f32]|mesh.indices.iter().flat_map(|&index|values[(index as usize)*3..(index as usize)*3+3].iter().copied()).collect::<Vec<_>>();
  let positions:Vec<f32>=serde_json::from_value(row["positions"].clone()).unwrap();let normals:Vec<f32>=serde_json::from_value(row["normals"].clone()).unwrap();
  assert_eq!(expand(&mesh.positions),positions,"{}",row["id"]);assert_eq!(expand(&mesh.normals),normals,"{}",row["id"]);
 }
}

#[test]
fn obj_without_normals_keeps_faces_and_invalid_references_are_refused() {
 let mesh=mesh_from_obj("v 0 0 0\nv 2 0 0\nv 0 3 0\nf 1 2 3\n").unwrap();
 assert_eq!(mesh.positions,[0.,0.,0.,2.,0.,0.,0.,3.,0.]);assert_eq!(mesh.indices,[0,1,2]);assert_eq!(mesh.normals,[0.,0.,1.,0.,0.,1.,0.,0.,1.]);
 assert!(mesh_from_obj("v 0 0 0\nf 1 2 3\n").is_err());
 assert!(mesh_from_obj("v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1//1 2//1 3//1\n").is_err());
}

#[test]
fn obj_round_trip_preserves_positions_and_indices() {
    let mesh = tetra_mesh_fixture();
    let bytes = ObjExporter.export(&mesh).expect("export obj");
    let decoded = ObjImporter.import(&bytes).expect("import obj");
    assert_positions_close(&decoded.positions, &mesh.positions);
    assert_eq!(decoded.indices, mesh.indices);
}
