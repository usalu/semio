//! 🗽️ OBJ codec laws exercised through the public Mesh Engine API.
use semio_framework_mesh_engine::{MeshData, TriangulationRefusal};
use semio_framework_mesh_engine::face_triangulation::triangulate_face;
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

fn surface_area(positions: &[[f64; 3]], indices: &[u32]) -> f64 {
    indices.chunks_exact(3).map(|triangle| {
        let [a, b, c] = [0, 1, 2].map(|corner| positions[triangle[corner] as usize]);
        let u: [f64; 3] = std::array::from_fn(|axis| b[axis] - a[axis]);
        let v: [f64; 3] = std::array::from_fn(|axis| c[axis] - a[axis]);
        [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]].iter().map(|value| value * value).sum::<f64>().sqrt() / 2.0
    }).sum()
}

fn face_fixture() -> serde_json::Value {
    serde_json::from_str(test_inputs::text("🧪️tests/🧫️fixtures/🔺️face-triangulation/🔣️.json")).unwrap()
}

#[test]
fn faces_are_triangulated_exactly_or_refused() {
    let fixture = face_fixture();
    let ring = |value: &serde_json::Value| serde_json::from_value::<Vec<[f64; 3]>>(value.clone()).unwrap();
    for row in fixture["faces"].as_array().unwrap() {
        let outer = ring(&row["outer"]);
        let holes: Vec<_> = row["holes"].as_array().unwrap().iter().map(ring).collect();
        let triangles = triangulate_face(&outer, &holes).unwrap_or_else(|refusal| panic!("{}: {refusal}", row["name"]));
        assert_eq!(triangles.len() as u64, row["triangles"].as_u64().unwrap(), "{}", row["name"]);
        let positions: Vec<_> = outer.iter().chain(holes.iter().flatten()).copied().collect();
        let area = surface_area(&positions, &triangles.concat());
        assert!((area - row["area"].as_f64().unwrap()).abs() < 1e-9, "{}: {area}", row["name"]);
    }
    for row in fixture["refusals"].as_array().unwrap() {
        let holes: Vec<_> = row["holes"].as_array().unwrap().iter().map(ring).collect();
        assert_eq!(triangulate_face(&ring(&row["outer"]), &holes).err().map(TriangulationRefusal::id), row["refusal"].as_str(), "{}", row["name"]);
    }
}

#[test]
fn obj_polygons_cover_exactly_their_outline() {
    for row in face_fixture()["obj"].as_array().unwrap() {
        let result = mesh_from_obj(row["text"].as_str().unwrap());
        if row["refusal"].is_null() {
            let mesh = result.unwrap();
            assert_eq!(mesh.indices.len() as u64 / 3, row["triangles"].as_u64().unwrap(), "{}", row["name"]);
            let positions: Vec<[f64; 3]> = mesh.positions.chunks_exact(3).map(|point| std::array::from_fn(|axis| f64::from(point[axis]))).collect();
            let area = surface_area(&positions, &mesh.indices);
            assert!((area - row["area"].as_f64().unwrap()).abs() < 1e-6, "{}: {area}", row["name"]);
        } else {
            let refusal = TriangulationRefusal::ALL.into_iter().find(|refusal| Some(refusal.id()) == row["refusal"].as_str()).unwrap();
            assert!(result.unwrap_err().ends_with(refusal.messages().0), "{}", row["name"]);
        }
    }
}
