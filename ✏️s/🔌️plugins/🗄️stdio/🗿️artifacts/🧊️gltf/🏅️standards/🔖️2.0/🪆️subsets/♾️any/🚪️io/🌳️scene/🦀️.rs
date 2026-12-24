//! 🌳️ Node hierarchy of glTF 2.0 (§3.5.3): local and world transforms, column-major, and the mesh instances of the default scene.

use crate::standards::v2_0::subsets::any::schema::snapshot::{GltfDocument, GltfNode};

/// 🔢️ A column-major 4x4 affine transform, the `node.matrix` layout.
pub type GltfMatrix = [f64; 16];

/// 🟰️ The transform that changes nothing.
pub const GLTF_IDENTITY_MATRIX: GltfMatrix = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

/// 📌️ One placement of `meshes[mesh]` by `nodes[node]`.
#[derive(Clone, Debug, PartialEq)]
pub struct GltfMeshInstance {
    pub node: usize,
    pub mesh: usize,
    pub world: GltfMatrix,
}

/// ✖️ `left * right`.
pub fn multiply_matrices(left: &GltfMatrix, right: &GltfMatrix) -> GltfMatrix {
    std::array::from_fn(|index| (0..4).map(|k| left[k * 4 + index % 4] * right[(index / 4) * 4 + k]).sum())
}

/// 📐️ `node.matrix`, else translation * rotation * scale.
pub fn node_local_matrix(node: &GltfNode) -> GltfMatrix {
    if let Some(matrix) = node.matrix {
        return matrix;
    }
    let [qx, qy, qz, qw] = node.rotation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
    let [sx, sy, sz] = node.scale.unwrap_or([1.0; 3]);
    let [tx, ty, tz] = node.translation.unwrap_or([0.0; 3]);
    [
        (1.0 - 2.0 * (qy * qy + qz * qz)) * sx, 2.0 * (qx * qy + qz * qw) * sx, 2.0 * (qx * qz - qy * qw) * sx, 0.0,
        2.0 * (qx * qy - qz * qw) * sy, (1.0 - 2.0 * (qx * qx + qz * qz)) * sy, 2.0 * (qy * qz + qx * qw) * sy, 0.0,
        2.0 * (qx * qz + qy * qw) * sz, 2.0 * (qy * qz - qx * qw) * sz, (1.0 - 2.0 * (qx * qx + qy * qy)) * sz, 0.0,
        tx, ty, tz, 1.0,
    ]
}

/// 📍️ A position moved by `matrix`.
pub fn transform_point(matrix: &GltfMatrix, point: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|row| matrix[row] * point[0] + matrix[4 + row] * point[1] + matrix[8 + row] * point[2] + matrix[12 + row])
}

/// 🪞️ Whether `matrix` mirrors, which reverses triangle winding (§3.7.4).
pub fn mirrors(matrix: &GltfMatrix) -> bool {
    let [x, y, z] = linear_columns(matrix);
    dot(x, cross(y, z)) < 0.0
}

/// 🧷️ A unit normal moved by the inverse transpose of `matrix`; zero where the transform is degenerate.
pub fn transform_normal(matrix: &GltfMatrix, normal: [f64; 3]) -> [f64; 3] {
    let [x, y, z] = linear_columns(matrix);
    let cofactors = [cross(y, z), cross(z, x), cross(x, y)];
    let sign = if mirrors(matrix) { -1.0 } else { 1.0 };
    let moved: [f64; 3] = std::array::from_fn(|row| sign * (cofactors[0][row] * normal[0] + cofactors[1][row] * normal[1] + cofactors[2][row] * normal[2]));
    let length = dot(moved, moved).sqrt();
    if length > 0.0 { moved.map(|value| value / length) } else { [0.0; 3] }
}

fn linear_columns(matrix: &GltfMatrix) -> [[f64; 3]; 3] {
    std::array::from_fn(|column| std::array::from_fn(|row| matrix[column * 4 + row]))
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// 🎬️ Every mesh placement of the default scene (`scene`, else the first scene, else every parentless node), parents before
/// children in listed order. Out-of-range indices and nodes reached twice (§3.5.2 requires a forest) are refused.
pub fn default_scene_mesh_instances(document: &GltfDocument) -> Result<Vec<GltfMeshInstance>, String> {
    let roots: Vec<usize> = match document.scene.or((!document.scenes.is_empty()).then_some(0)) {
        Some(index) => document.scenes.get(index).ok_or_else(|| format!("scene index {index} out of range"))?.nodes.clone(),
        None => {
            let children: std::collections::BTreeSet<usize> = document.nodes.iter().flat_map(|node| node.children.iter().copied()).collect();
            (0..document.nodes.len()).filter(|index| !children.contains(index)).collect()
        }
    };
    let mut visited = vec![false; document.nodes.len()];
    let mut stack: Vec<(usize, GltfMatrix)> = roots.into_iter().rev().map(|root| (root, GLTF_IDENTITY_MATRIX)).collect();
    let mut instances = Vec::new();
    while let Some((index, parent)) = stack.pop() {
        let node = document.nodes.get(index).ok_or_else(|| format!("node index {index} out of range"))?;
        if std::mem::replace(&mut visited[index], true) {
            return Err(format!("node {index} is reached twice: the node hierarchy must be a forest"));
        }
        let world = multiply_matrices(&parent, &node_local_matrix(node));
        if let Some(mesh) = node.mesh {
            if mesh >= document.meshes.len() {
                return Err(format!("mesh index {mesh} of node {index} out of range"));
            }
            instances.push(GltfMeshInstance { node: index, mesh, world });
        }
        stack.extend(node.children.iter().rev().map(|child| (*child, world)));
    }
    Ok(instances)
}
