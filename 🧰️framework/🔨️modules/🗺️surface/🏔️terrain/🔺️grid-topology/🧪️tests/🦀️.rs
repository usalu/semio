use super::*;
use serde_json::Value;

#[test]
fn faces_keep_the_plane_triangulation_and_drop_faces_touching_missing_samples() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let [columns, rows] = ["columns", "rows"].map(|key| case[key].as_u64().unwrap() as u32);
        let topology = TerrainGridTopology::new([columns, rows], case["missingSamples"].as_str());
        let faces = topology.faces().map(|face| {
            let [a, b, c] = face.vertices;
            if a < b && a < c { [a, b, c] } else if b < c { [b, c, a] } else { [c, a, b] }
        }).collect::<Vec<_>>();
        assert_eq!(faces.len() as u64, case["faceCount"].as_u64().unwrap(), "{}", case["name"]);
        if let Some(expected) = case.get("faces") {
            assert_eq!(serde_json::json!(faces), *expected, "{}", case["name"]);
        }
        for vertex in 0..columns * rows {
            let [column, row] = topology.sample(vertex);
            assert_eq!([column, row], [vertex % columns, rows - 1 - vertex / columns]);
            let present = !case["missing"].as_array().unwrap().iter().any(|ordinal| ordinal.as_u64() == Some(u64::from(row * columns + column)));
            assert_eq!(topology.is_present(vertex / columns, vertex % columns), present, "{}", case["name"]);
            let used = topology.faces().any(|face| face.vertices.contains(&vertex));
            assert_eq!(topology.vertex_has_face(vertex / columns, vertex % columns), used, "{} {vertex}", case["name"]);
        }
    }
}

#[test]
fn face_lookup_returns_a_supported_face_with_weights_that_rebuild_the_point() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let [columns, rows] = ["columns", "rows"].map(|key| case[key].as_u64().unwrap() as u32);
        let topology = TerrainGridTopology::new([columns, rows], case["missingSamples"].as_str());
        for face in topology.faces().take(64) {
            let corners = face.vertices.map(|vertex| [f64::from(vertex % columns), f64::from(vertex / columns)]);
            let centroid: [f64; 2] = std::array::from_fn(|axis| corners.iter().map(|corner| corner[axis]).sum::<f64>() / 3.0);
            let found = topology.face_at(centroid).expect("a supported point has a face");
            assert_eq!(found.vertices, face.vertices);
            assert!(found.weights(centroid).into_iter().all(|weight| (weight - 1.0 / 3.0).abs() < 1e-9));
        }
        assert!(topology.face_at([-0.5, 0.0]).is_none());
        assert!(topology.face_at([f64::from(columns), 0.0]).is_none());
    }
}
