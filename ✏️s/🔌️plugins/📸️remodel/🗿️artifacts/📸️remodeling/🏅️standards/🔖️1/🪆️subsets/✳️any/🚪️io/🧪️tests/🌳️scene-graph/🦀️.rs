//! 🌳️ A glTF scene graph with nested, mirrored and instanced nodes read through the model import equals the shared OBJ expectation.
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::{exchange::import_file, scene_mesh_data};

/// 🔢️ The numbers of every fixture line with one tag, in file order.
fn numbers(expected: &str, tag: &str) -> Vec<f32> {
    expected.lines().filter(|line| line.split_whitespace().next() == Some(tag)).flat_map(|line| line.split_whitespace().skip(1)).map(|word| word.parse::<f32>().expect("fixture number")).collect()
}

/// 🌍️ The glTF-space triples of the fixture in the z-up world.
fn upright(values: &[f32]) -> Vec<f32> {
    values.chunks_exact(3).flat_map(|v| [v[0], -v[2], v[1]]).collect()
}

/// 🧭️ Every three components scaled to unit length.
fn directions(values: &[f32]) -> Vec<f32> {
    values.chunks_exact(3).flat_map(|v| {
        let length = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        [v[0] / length, v[1] / length, v[2] / length]
    }).collect()
}

/// 📏️ Whether two flat buffers agree componentwise.
fn close(actual: &[f32], expected: &[f32]) -> bool {
    actual.len() == expected.len() && actual.iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-5)
}

#[test]
fn scene_graph_gltf_import_matches_the_obj_expectation() {
    let gltf: &[u8] = include_bytes!("../../../../../../../../../../🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔺️mesh/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎬️gltf/🔖️2.0/✳️any/🧪️tests/🧩️fixtures/🌳️scene-graph/🧊️.gltf");
    let expected = include_str!("../../../../../../../../../../🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔺️mesh/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎬️gltf/🔖️2.0/✳️any/🧪️tests/🧩️fixtures/🌳️scene-graph/🗽️.obj");
    let scene = import_file("scene-graph.gltf", gltf).expect("import").scene;
    let mesh = scene_mesh_data(&scene).expect("stored mesh");
    let corners: Vec<u32> = numbers(expected, "f").iter().map(|index| *index as u32 - 1).collect();
    assert_eq!(mesh.indices.len() / 3, corners.len() / 3);
    assert_eq!(mesh.indices, corners);
    assert!(close(&mesh.positions, &upright(&numbers(expected, "v"))), "{:?}", mesh.positions);
    assert!(close(&directions(&mesh.normals), &directions(&upright(&numbers(expected, "vn")))), "{:?}", mesh.normals);
}
