//! 🎛️ Pure mesh editing operations. Every operation takes a mesh, a [`MeshSelection`] and typed parameters and returns a new mesh
//! or a [`MeshFault`]; the input is never touched, so a live preview and the confirmed edit are the same call. Operations work on a
//! polygon view that carries the provenance of every vertex, corner, edge and face, so UVs, seams, attributes, materials,
//! textures and shading of untouched faces survive every edit.

use semio_framework_3d_mesh_document::{EdgeId, HalfedgeMesh};
use semio_framework_3d_mesh_operations_kernel::{finite, polygon, positive, stepping, stepping_normals};
pub use semio_framework_3d_mesh_operations_kernel::{selected_faces, selected_vertices, Fuel, MeshEdit, MeshFault, MeshOperationResult, MeshSelection, Stepped, FUEL_CHUNK, MAXIMUM_FACES};

#[path = "✂️extrude/🦀️.rs"]
mod extrude;
#[path = "🪚️bevel/🦀️.rs"]
mod bevel;
#[path = "🔳️subdivide/🦀️.rs"]
mod subdivide;
#[path = "🧲️weld/🦀️.rs"]
mod weld;
#[path = "🔪️cut/🦀️.rs"]
mod cut;
#[path = "🪶️decimate/🦀️.rs"]
mod decimate;
#[path = "🎯️select/🦀️.rs"]
mod select;
#[path = "🗿️object/🦀️.rs"]
mod object;

pub use bevel::{bevel, BevelParams};
pub use cut::{element_points, knife_path, bridge, fill_holes, knife, recalculate_normals, triangulate, triangulate_stepped, KnifeParams};
pub use decimate::{decimate, decimate_stepped, DecimateParams};
pub use extrude::{extrude, inset, ExtrudeParams, InsetParams};
pub use object::{join, join_stepped, place, statistics, MeshStatistics, Placement};
pub use select::{grow, invert_selection, linked, loop_selection, ring_selection, select_all, select_similar, shrink, SimilarBy};
pub use subdivide::{loop_cut, subdivide, subdivide_stepped, LoopCutParams, SubdivideParams};
pub use weld::{delete, dissolve, merge, mirror, MergeMode, MergeParams, MirrorParams};

use polygon::Poly;

//#region 🔖️Elements
/// 🔁️ Flips the orientation of the selected faces.
pub fn flip_faces(mesh: &HalfedgeMesh, selection: &MeshSelection) -> MeshOperationResult {
    let mut poly = Poly::load(mesh);
    let faces = poly.faces_of(selection)?;
    for &face in &faces {
        poly.flip(face);
    }
    poly.finish_faces(faces)
}

/// 🪡️ Marks or clears texture seams on the selected edges.
pub fn mark_seam(mesh: &HalfedgeMesh, selection: &MeshSelection, seam: bool) -> MeshOperationResult {
    let poly = Poly::load(mesh);
    let edges = poly.edges_of(selection)?;
    let mut marked = mesh.clone();
    let halves = poly.halfedges_by_edge();
    let ids: Vec<EdgeId> = edges.iter().flat_map(|key| halves.get(key).into_iter().flatten().copied()).map(EdgeId).collect();
    if ids.iter().all(|id| mesh.is_uv_seam(*id) == seam) {
        return Err(MeshFault::NoChange);
    }
    marked.mark_uv_seam(&ids, seam);
    Ok(MeshEdit { mesh: marked, selection: selection.clone() })
}

/// 🌗️ Sets smooth or flat shading on the selected faces.
pub fn set_shading(mesh: &HalfedgeMesh, selection: &MeshSelection, smooth: bool) -> MeshOperationResult {
    let mut poly = Poly::load(mesh);
    let faces = poly.faces_of(selection)?;
    if faces.iter().all(|&face| poly.faces[face].smooth == smooth) {
        return Err(MeshFault::NoChange);
    }
    for &face in &faces {
        poly.faces[face].smooth = smooth;
        poly.faces[face].dirty = true;
    }
    poly.finish_faces(faces)
}
//#endregion 🔖️Elements

//#region 🔖️Transform
/// 🧲️ A scale, rotation and translation about a pivot, applied in that order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransformParams {
    pub translate: [f32; 3],
    pub rotate_axis: [f32; 3],
    pub angle: f32,
    pub scale: [f32; 3],
    pub pivot: Option<[f32; 3]>,
}

impl Default for TransformParams {
    fn default() -> Self {
        Self { translate: [0.0; 3], rotate_axis: [0.0, 1.0, 0.0], angle: 0.0, scale: [1.0; 3], pivot: None }
    }
}

/// 🎯️ The centre of the selected vertices.
pub fn selection_center(mesh: &HalfedgeMesh, selection: &MeshSelection) -> Option<[f32; 3]> {
    let poly = Poly::load(mesh);
    let vertices = poly.vertices_of(selection).ok()?;
    Some(polygon::narrow(poly.center(&vertices)))
}

/// 🧲️ Moves, rotates and scales the vertices of the selection.
pub fn transform_selection(mesh: &HalfedgeMesh, selection: &MeshSelection, params: &TransformParams) -> MeshOperationResult {
    finite(&params.translate)?;
    finite(&params.rotate_axis)?;
    finite(&params.scale)?;
    finite(&[params.angle])?;
    if params.scale.contains(&0.0) {
        return Err(MeshFault::InvalidParameter);
    }
    let mut poly = Poly::load(mesh);
    let vertices = poly.vertices_of(selection)?;
    let pivot = params.pivot.map_or_else(|| poly.center(&vertices), polygon::widen);
    let axis = polygon::unit(polygon::widen(params.rotate_axis));
    if params.angle != 0.0 && axis == [0.0; 3] {
        return Err(MeshFault::InvalidParameter);
    }
    let (sin, cos) = f64::from(params.angle).sin_cos();
    for &vertex in &vertices {
        let local: [f64; 3] = std::array::from_fn(|i| (poly.points[vertex][i] - pivot[i]) * f64::from(params.scale[i]));
        let turned = if params.angle == 0.0 {
            local
        } else {
            let cross = polygon::cross(axis, local);
            let dot = polygon::dot(axis, local);
            std::array::from_fn(|i| local[i] * cos + cross[i] * sin + axis[i] * dot * (1.0 - cos))
        };
        poly.points[vertex] = std::array::from_fn(|i| pivot[i] + turned[i] + f64::from(params.translate[i]));
    }
    poly.touch(&vertices);
    poly.finish(selection.clone())
}

/// 🧮️ World-space grid snapping for an object with the given transform (rotation in radians, applied X then Y then Z).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SnapParams {
    pub grid: f32,
    pub position: [f32; 3],
    pub rotation: [f32; 3],
    pub scale: [f32; 3],
}

impl Default for SnapParams {
    fn default() -> Self {
        Self { grid: 0.25, position: [0.0; 3], rotation: [0.0; 3], scale: [1.0; 3] }
    }
}

/// 🧮️ Rounds the selected vertices to the world grid.
pub fn snap(mesh: &HalfedgeMesh, selection: &MeshSelection, params: &SnapParams) -> MeshOperationResult {
    positive(params.grid)?;
    finite(&params.position)?;
    finite(&params.rotation)?;
    finite(&params.scale)?;
    if params.scale.contains(&0.0) {
        return Err(MeshFault::InvalidParameter);
    }
    let mut poly = Poly::load(mesh);
    let vertices = poly.vertices_of(selection)?;
    let matrix = polygon::euler(params.rotation);
    let grid = f64::from(params.grid);
    let mut moved = Vec::new();
    for &vertex in &vertices {
        let local = poly.points[vertex];
        let scaled: [f64; 3] = std::array::from_fn(|i| local[i] * f64::from(params.scale[i]));
        let world: [f64; 3] = std::array::from_fn(|i| polygon::dot(matrix[i], scaled) + f64::from(params.position[i]));
        let snapped: [f64; 3] = world.map(|value| (value / grid).round() * grid);
        if snapped.iter().zip(&world).all(|(a, b)| (a - b).abs() < 1e-6) {
            continue;
        }
        let relative: [f64; 3] = std::array::from_fn(|i| snapped[i] - f64::from(params.position[i]));
        poly.points[vertex] = std::array::from_fn(|i| (matrix[0][i] * relative[0] + matrix[1][i] * relative[1] + matrix[2][i] * relative[2]) / f64::from(params.scale[i]));
        moved.push(vertex);
    }
    if moved.is_empty() {
        return Err(MeshFault::NoChange);
    }
    poly.touch(&moved);
    poly.finish(selection.clone())
}
//#endregion 🔖️Transform
