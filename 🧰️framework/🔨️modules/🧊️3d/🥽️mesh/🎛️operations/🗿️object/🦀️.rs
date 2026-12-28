//! 🗿️ Whole-mesh operations of object management: measures, baking a placement into the vertices and joining meshes.

use super::stepping::{complete, Fuel, Stepped};
use super::polygon::{dot, length, newell, Point, Poly};
use super::{finite, MeshFault, MAXIMUM_FACES};
use semio_framework_3d_mesh_document::{EdgeId, HalfedgeMesh, MeshAttributeDomain, MeshAttributeSemantic, MeshTexture};
use semio_framework_value::DslValue;
use std::collections::BTreeMap;
use std::sync::Arc;

/// 📍️ Where an object stands: translation, rotation in degrees (X, then Y, then Z) and scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    pub position: [f32; 3],
    pub rotation: [f32; 3],
    pub scale: [f32; 3],
}

impl Default for Placement {
    fn default() -> Self {
        Self { position: [0.0; 3], rotation: [0.0; 3], scale: [1.0; 3] }
    }
}

impl Placement {
    fn matrix(&self) -> [Point; 3] {
        super::polygon::euler(self.rotation.map(f32::to_radians))
    }

    /// 🌐️ Express a document-space linear map in mesh coordinates, around a separate pivot.
    pub fn document_linear_in_mesh(&self, linear: [[f64; 3]; 3]) -> Option<[[f64; 3]; 3]> {
        self.check().ok()?;
        let scale = self.scale.map(f64::from);
        let rotation = self.matrix();
        let columns = [0, 1, 2].map(|column| [0, 1, 2].map(|row| rotation[row][column]));
        let mapped = columns.map(|column| linear.map(|row| dot(row, column)));
        Some(std::array::from_fn(|row| std::array::from_fn(|column| {
            dot(columns[row], mapped[column]) * scale[column] / scale[row]
        })))
    }

    /// 📍️ A mesh-space point in document space.
    pub fn apply(&self, point: [f32; 3]) -> [f32; 3] {
        let scaled: Point = std::array::from_fn(|i| f64::from(point[i]) * f64::from(self.scale[i]));
        let matrix = self.matrix();
        std::array::from_fn(|i| (dot(matrix[i], scaled) + f64::from(self.position[i])) as f32)
    }

    /// 📍️ A document-space point in mesh space.
    pub fn invert(&self, point: [f32; 3]) -> [f32; 3] {
        let matrix = self.matrix();
        let relative: Point = std::array::from_fn(|i| f64::from(point[i]) - f64::from(self.position[i]));
        std::array::from_fn(|i| ((matrix[0][i] * relative[0] + matrix[1][i] * relative[1] + matrix[2][i] * relative[2]) / f64::from(self.scale[i])) as f32)
    }

    /// 🧭️ A document-space normal value in mesh space.
    fn local_normal(&self, value: &DslValue) -> DslValue {
        let Some(normal) = value.as_array().filter(|parts| parts.len() == 3).map(|parts| std::array::from_fn::<f64, 3, _>(|i| parts[i].as_f64().unwrap_or(0.0))) else { return value.clone() };
        let matrix = self.matrix();
        let local = super::polygon::unit(std::array::from_fn(|i| (matrix[0][i] * normal[0] + matrix[1][i] * normal[1] + matrix[2][i] * normal[2]) * f64::from(self.scale[i])));
        DslValue::Array(local.into_iter().map(DslValue::float).collect())
    }

    fn check(&self) -> Result<(), MeshFault> {
        finite(&self.position)?;
        finite(&self.rotation)?;
        finite(&self.scale)?;
        (!self.scale.contains(&0.0)).then_some(()).ok_or(MeshFault::InvalidParameter)
    }
}

/// 📏️ Counts, measures and bounds of a mesh as placed; `volume` is `None` for an open surface.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MeshStatistics {
    pub vertices: usize,
    pub edges: usize,
    pub faces: usize,
    pub triangles: usize,
    pub area: f64,
    pub volume: Option<f64>,
    pub min: [f32; 3],
    pub max: [f32; 3],
}

/// 📏️ Measures `mesh` standing at `placement`.
pub fn statistics(mesh: &HalfedgeMesh, placement: &Placement) -> MeshStatistics {
    let points: Vec<[f32; 3]> = mesh.vertices.iter().map(|vertex| placement.apply(vertex.position)).collect();
    let mut uses: BTreeMap<(u32, u32), usize> = BTreeMap::new();
    let (mut area, mut volume, mut triangles) = (0.0, 0.0, 0);
    let polygons = mesh.polygons();
    for face in &polygons {
        for i in 0..face.len() {
            let (a, b) = (face[i], face[(i + 1) % face.len()]);
            *uses.entry((a.min(b), a.max(b))).or_default() += 1;
        }
        let corners: Vec<Point> = face.iter().map(|&v| super::polygon::widen(points[v as usize])).collect();
        let normal = newell(corners.iter().copied());
        area += length(normal) * 0.5;
        volume += dot(corners[0], normal) / 6.0;
        triangles += face.len().saturating_sub(2);
    }
    let closed = !polygons.is_empty() && uses.values().all(|&count| count == 2);
    let mirrored = placement.scale.iter().filter(|s| **s < 0.0).count() % 2 == 1;
    let bound = |pick: fn(f32, f32) -> f32| points.iter().copied().reduce(|a, b| std::array::from_fn(|i| pick(a[i], b[i]))).unwrap_or_default();
    MeshStatistics { vertices: points.len(), edges: uses.len(), faces: polygons.len(), triangles, area, volume: closed.then_some(if mirrored { -volume } else { volume }), min: bound(f32::min), max: bound(f32::max) }
}

/// 📌️ Bakes a placement into the vertices, keeping the surface oriented outwards when the placement mirrors.
pub fn place(mesh: &HalfedgeMesh, placement: &Placement) -> Result<HalfedgeMesh, MeshFault> {
    complete(async |fuel: &Fuel| place_steps(fuel, mesh, placement).await)
}

async fn place_steps(fuel: &Fuel, mesh: &HalfedgeMesh, placement: &Placement) -> Result<HalfedgeMesh, MeshFault> {
    placement.check()?;
    let mut poly = Poly::load_stepped(fuel, mesh).await;
    for (index, point) in poly.points.iter_mut().enumerate() {
        fuel.at(index).await;
        *point = super::polygon::widen(placement.apply(super::polygon::narrow(*point)));
    }
    let mirrored = placement.scale.iter().filter(|s| **s < 0.0).count() % 2 == 1;
    for face in 0..poly.faces.len() {
        fuel.at(face).await;
        poly.faces[face].dirty = true;
        if mirrored {
            poly.flip(face);
            poly.faces[face].flipped = !poly.faces[face].flipped;
        }
    }
    poly.build_stepped(fuel).await.map(|(mesh, _)| mesh)
}

/// 🧩️ One mesh made of all `parts`, each baked from its placement into the space of `into`. Vertices, faces, UVs, shading,
/// seams and materials of every part survive; attribute channels survive when every part declares them alike.
pub fn join(parts: &[(&HalfedgeMesh, Placement)], into: &Placement) -> Result<HalfedgeMesh, MeshFault> {
    complete(async |fuel: &Fuel| join_steps(fuel, parts, into).await)
}

/// 🪜️ [`join`] as a stepped operation.
pub fn join_stepped(parts: Vec<(Arc<HalfedgeMesh>, Placement)>, into: Placement) -> Stepped<Result<HalfedgeMesh, MeshFault>> {
    Stepped::new(|fuel| async move {
        let mut borrowed: Vec<(&HalfedgeMesh, Placement)> = Vec::with_capacity(parts.len());
        for (mesh, placement) in &parts {
            borrowed.push((mesh.as_ref(), *placement));
        }
        join_steps(&fuel, &borrowed, &into).await
    })
}

async fn join_steps(fuel: &Fuel, parts: &[(&HalfedgeMesh, Placement)], into: &Placement) -> Result<HalfedgeMesh, MeshFault> {
    into.check()?;
    if parts.iter().map(|(mesh, _)| mesh.face_count()).sum::<usize>() > MAXIMUM_FACES {
        return Err(MeshFault::TooLarge);
    }
    let mut positions = Vec::new();
    let mut faces = Vec::new();
    let mut placed = Vec::new();
    for (mesh, placement) in parts {
        let mesh = place_steps(fuel, mesh, placement).await?;
        let offset = positions.len() as u32;
        positions.extend(mesh.positions().into_iter().map(|point| into.invert(point)));
        faces.extend(mesh.polygons().into_iter().map(|face| face.into_iter().map(|v| v + offset).collect::<Vec<_>>()));
        placed.push(mesh);
    }
    fuel.burn().await;
    let mut joined = HalfedgeMesh::from_faces(&positions, &faces).map_err(|_| MeshFault::Degenerate)?;
    let (mut face_base, mut seams) = (0, Vec::new());
    let mut materials: BTreeMap<String, semio_framework_value::DslValue> = BTreeMap::new();
    let mut textures: BTreeMap<String, MeshTexture> = BTreeMap::new();
    let mut corners = vec![(0, 0); joined.halfedges.len()];
    let mut edges = vec![(0, 0); joined.halfedges.len()];
    for (part, mesh) in placed.iter().enumerate() {
        for face in 0..mesh.face_count() {
            fuel.at(face).await;
            let target = face_base + face;
            joined.faces[target].smooth = mesh.faces[face].smooth;
            let ring = |mesh: &HalfedgeMesh, face: usize| mesh.face_halfedge_ids(semio_framework_3d_mesh_document::FaceId(face as u32)).map_err(|_| MeshFault::Degenerate);
            let (from, to) = (ring(mesh, face)?, ring(&joined, target)?);
            let (n, flipped) = (from.len(), mesh.faces[face].flipped);
            for (i, &h) in to.iter().enumerate() {
                let corner = from[if flipped { n - 1 - i } else { i }];
                let edge = from[if flipped { (2 * n - 2 - i) % n } else { i }];
                joined.halfedges[h as usize].uv = mesh.halfedges[corner as usize].uv;
                corners[h as usize] = (part, corner as usize);
                edges[h as usize] = (part, edge as usize);
                if mesh.is_uv_seam(EdgeId(edge)) {
                    seams.push(EdgeId(h));
                }
            }
        }
        face_base += mesh.face_count();
        for (name, value) in mesh.materials.iter() {
            if materials.insert(name.clone(), value.clone()).is_some_and(|held| held != *value) {
                return Err(MeshFault::MaterialConflict);
            }
        }
        for (name, value) in mesh.textures.iter() {
            if textures.insert(name.clone(), value.clone()).is_some_and(|held| held != *value) {
                return Err(MeshFault::MaterialConflict);
            }
        }
    }
    joined.mark_uv_seam(&seams, true);
    joined.materials = materials.into_iter().collect();
    joined.textures = textures.into_iter().collect();
    if let Some(first) = placed.first() {
        for (name, attribute) in first.attributes.iter() {
            let shared: Vec<_> = placed.iter().filter_map(|mesh| mesh.attributes.get(name)).filter(|held| held.domain == attribute.domain && held.semantic == attribute.semantic).collect();
            if shared.len() != placed.len() {
                continue;
            }
            let sample = |part: usize, element: usize| {
                let held = shared[part];
                let value = held.values[held.indices.as_ref().map_or(element, |indices| indices[element] as usize)].clone();
                if attribute.semantic == MeshAttributeSemantic::Normal {
                    into.local_normal(&value)
                } else {
                    value
                }
            };
            let values: Vec<_> = match attribute.domain {
                MeshAttributeDomain::Corner => corners.iter().map(|&(part, element)| sample(part, element)).collect(),
                MeshAttributeDomain::Edge => edges.iter().map(|&(part, element)| sample(part, element)).collect(),
                _ => shared.iter().enumerate().flat_map(|(part, held)| (0..held.domain_len()).map(move |element| (part, element))).map(|(part, element)| sample(part, element)).collect(),
            };
            let mut merged = attribute.clone();
            merged.values = values;
            merged.indices = None;
            joined.attributes.insert(name.clone(), merged);
        }
    }
    super::stepping_normals(fuel, joined).await
}
