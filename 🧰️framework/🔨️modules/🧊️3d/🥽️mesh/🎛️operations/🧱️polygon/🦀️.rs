//! 🧱️ The editable polygon view of a half-edge mesh: every vertex, corner, edge and face records where it came from, so the
//! rebuild copies attributes, UVs, seams and materials instead of guessing them.

use super::stepping::{complete, Fuel};
use super::{MeshEdit, MeshFault, MeshOperationResult, MeshSelection, MAXIMUM_FACES};
use semio_framework_3d_mesh_document::{EdgeId, FaceId, HalfEdge, HalfedgeMesh, MeshAttribute, MeshAttributeDomain, MeshAttributeInterpolation, MeshAttributeSemantic, MeshFace, MeshVertex, VertexId};
use semio_framework_value::DslValue;
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub type Point = [f64; 3];
/// 🧪️ Weighted sources of one element in the base mesh.
pub type Blend = Vec<(u32, f32)>;
/// 🔑️ An undirected edge as its ordered vertex pair.
pub type EdgeKey = (usize, usize);

pub fn key(a: usize, b: usize) -> EdgeKey {
    (a.min(b), a.max(b))
}

//#region 🔖️Vectors
pub fn add(a: Point, b: Point) -> Point {
    std::array::from_fn(|i| a[i] + b[i])
}

pub fn sub(a: Point, b: Point) -> Point {
    std::array::from_fn(|i| a[i] - b[i])
}

pub fn scale(a: Point, s: f64) -> Point {
    a.map(|v| v * s)
}

pub fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: Point, b: Point) -> Point {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

pub fn length(a: Point) -> f64 {
    dot(a, a).sqrt()
}

pub fn unit(a: Point) -> Point {
    let l = length(a);
    if l > 1e-12 {
        scale(a, 1.0 / l)
    } else {
        [0.0; 3]
    }
}

pub fn lerp(a: Point, b: Point, t: f64) -> Point {
    add(a, scale(sub(b, a), t))
}

pub fn widen(a: [f32; 3]) -> Point {
    a.map(f64::from)
}

pub fn narrow(a: Point) -> [f32; 3] {
    a.map(|v| v as f32)
}

/// 🧭️ Row-major rotation matrix of XYZ Euler angles in radians (`Rz * Ry * Rx`).
pub fn euler(rotation: [f32; 3]) -> [Point; 3] {
    let [(sx, cx), (sy, cy), (sz, cz)] = rotation.map(|angle| f64::from(angle).sin_cos());
    [[cy * cz, sx * sy * cz - cx * sz, cx * sy * cz + sx * sz], [cy * sz, sx * sy * sz + cx * cz, cx * sy * sz - sx * cz], [-sy, sx * cy, cx * cy]]
}

/// 🧭️ Newell normal of a polygon, not normalized: its length is twice the area.
pub fn newell(points: impl Iterator<Item = Point> + Clone) -> Point {
    let mut normal = [0.0; 3];
    for (a, b) in points.clone().zip(points.clone().skip(1).chain(points.take(1))) {
        normal[0] += (a[1] - b[1]) * (a[2] + b[2]);
        normal[1] += (a[2] - b[2]) * (a[0] + b[0]);
        normal[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    normal
}
//#endregion 🔖️Vectors

//#region 🔖️Records
/// 📐️ One corner of a face loop; `edge` names the base half-edge of the edge running from this corner to the next one.
#[derive(Clone, Debug)]
pub struct Corner {
    pub vertex: usize,
    pub uv: [f32; 2],
    pub from: Blend,
    pub edge: Option<u32>,
}

/// 🔷️ One face in wound order.
#[derive(Clone, Debug)]
pub struct Face {
    pub corners: Vec<Corner>,
    pub smooth: bool,
    pub flipped: bool,
    pub source: u32,
    pub dirty: bool,
}

impl Face {
    pub fn len(&self) -> usize {
        self.corners.len()
    }

    pub fn vertex(&self, index: usize) -> usize {
        self.corners[index % self.corners.len()].vertex
    }

    pub fn loop_of(&self) -> impl Iterator<Item = usize> + Clone + '_ {
        self.corners.iter().map(|corner| corner.vertex)
    }
}

/// 🧱️ The editable view.
#[derive(Clone, Debug)]
pub struct Poly<'a> {
    pub base: &'a HalfedgeMesh,
    pub points: Vec<Point>,
    pub origins: Vec<Blend>,
    pub faces: Vec<Face>,
}

/// 🔗️ The faces around each edge as `(face, corner index)`.
pub type EdgeFaces = BTreeMap<EdgeKey, Vec<(usize, usize)>>;
//#endregion 🔖️Records

impl<'a> Poly<'a> {
    //#region 🔖️Load
    pub fn load(base: &'a HalfedgeMesh) -> Self {
        complete(async |fuel: &Fuel| Self::load_stepped(fuel, base).await)
    }

    pub async fn load_stepped(fuel: &Fuel, base: &'a HalfedgeMesh) -> Self {
        let points = base.vertices.iter().map(|vertex| widen(vertex.position)).collect();
        let origins = (0..base.vertices.len()).map(|index| vec![(index as u32, 1.0)]).collect();
        let mut faces = Vec::with_capacity(base.faces.len());
        for (index, face) in base.faces.iter().enumerate() {
                fuel.at(index).await;
                let ring = base.face_halfedge_ids(FaceId(index as u32)).unwrap_or_default();
                let closes = ring.len() > 3 && base.halfedges[ring[0] as usize].vertex == base.halfedges[ring[ring.len() - 1] as usize].vertex;
                let n = ring.len() - usize::from(closes);
                let corners = (0..n)
                    .map(|j| {
                        let h = ring[if face.flipped { n - 1 - j } else { j }];
                        let edge = ring[if face.flipped { (2 * n - 2 - j) % n } else { j }];
                        let halfedge = &base.halfedges[h as usize];
                        Corner { vertex: halfedge.vertex as usize, uv: halfedge.uv, from: vec![(h, 1.0)], edge: Some(edge) }
                    })
                    .collect();
                faces.push(Face { corners, smooth: face.smooth, flipped: face.flipped, source: index as u32, dirty: false });
        }
        Self { base, points, origins, faces }
    }
    //#endregion 🔖️Load

    //#region 🔖️Queries
    pub fn normal(&self, face: usize) -> Point {
        unit(newell(self.faces[face].loop_of().map(|v| self.points[v])))
    }

    pub fn centroid(&self, face: usize) -> Point {
        self.center(&self.faces[face].loop_of().collect::<Vec<_>>())
    }

    pub fn center(&self, vertices: &[usize]) -> Point {
        let sum = vertices.iter().fold([0.0; 3], |sum, &v| add(sum, self.points[v]));
        scale(sum, 1.0 / vertices.len().max(1) as f64)
    }

    pub fn edge_faces(&self) -> EdgeFaces {
        complete(async |fuel: &Fuel| self.edge_faces_stepped(fuel).await)
    }

    pub async fn edge_faces_stepped(&self, fuel: &Fuel) -> EdgeFaces {
        let mut map = EdgeFaces::new();
        for (index, face) in self.faces.iter().enumerate() {
            fuel.at(index).await;
            for j in 0..face.len() {
                map.entry(key(face.vertex(j), face.vertex(j + 1))).or_default().push((index, j));
            }
        }
        map
    }

    /// 🔗️ The faces around every vertex.
    pub fn vertex_faces(&self) -> Vec<Vec<usize>> {
        complete(async |fuel: &Fuel| self.vertex_faces_stepped(fuel).await)
    }

    pub async fn vertex_faces_stepped(&self, fuel: &Fuel) -> Vec<Vec<usize>> {
        let mut around = vec![Vec::new(); self.points.len()];
        for (index, face) in self.faces.iter().enumerate() {
            fuel.at(index).await;
            for v in face.loop_of() {
                around[v].push(index);
            }
        }
        around
    }

    /// 🔗️ The half-edge ids of the base mesh that name each edge.
    pub fn halfedges_by_edge(&self) -> BTreeMap<EdgeKey, Vec<u32>> {
        let mut map = BTreeMap::<EdgeKey, Vec<u32>>::new();
        for h in 0..self.base.halfedges.len() as u32 {
            if let Ok((a, b)) = self.base.edge_endpoints(EdgeId(h)) {
                map.entry(key(a.0 as usize, b.0 as usize)).or_default().push(h);
            }
        }
        map
    }

    /// 🔗️ The edge a base half-edge id names.
    pub fn edge_key(&self, edge: EdgeId) -> Result<EdgeKey, MeshFault> {
        let (a, b) = self.base.edge_endpoints(edge).map_err(|_| MeshFault::UnknownElement)?;
        Ok(key(a.0 as usize, b.0 as usize))
    }
    //#endregion 🔖️Queries

    //#region 🔖️Selection
    fn checked_vertices(&self, ids: &[VertexId]) -> Result<BTreeSet<usize>, MeshFault> {
        ids.iter().map(|id| ((id.0 as usize) < self.points.len()).then_some(id.0 as usize).ok_or(MeshFault::UnknownElement)).collect()
    }

    fn checked_faces(&self, ids: &[FaceId]) -> Result<BTreeSet<usize>, MeshFault> {
        ids.iter().map(|id| ((id.0 as usize) < self.faces.len()).then_some(id.0 as usize).ok_or(MeshFault::UnknownElement)).collect()
    }

    /// 🎯️ The vertices of the selection, ascending.
    pub fn vertices_of(&self, selection: &MeshSelection) -> Result<Vec<usize>, MeshFault> {
        let set: BTreeSet<usize> = match selection {
            MeshSelection::All => (0..self.points.len()).collect(),
            MeshSelection::Vertices(ids) => self.checked_vertices(ids)?,
            MeshSelection::Edges(ids) => {
                let mut set = BTreeSet::new();
                for &id in ids {
                    let (a, b) = self.edge_key(id)?;
                    set.extend([a, b]);
                }
                set
            }
            MeshSelection::Faces(ids) => self.checked_faces(ids)?.into_iter().flat_map(|f| self.faces[f].loop_of().collect::<Vec<_>>()).collect(),
        };
        if set.is_empty() {
            return Err(if self.points.is_empty() { MeshFault::Empty } else { MeshFault::NothingSelected });
        }
        Ok(set.into_iter().collect())
    }

    /// 🎯️ The edges of the selection: the named edges, or the edges whose both ends are selected.
    pub fn edges_of(&self, selection: &MeshSelection) -> Result<BTreeSet<EdgeKey>, MeshFault> {
        let all = self.edge_faces();
        let set: BTreeSet<EdgeKey> = match selection {
            MeshSelection::All => all.into_keys().collect(),
            MeshSelection::Edges(ids) => ids.iter().map(|&id| self.edge_key(id)).collect::<Result<_, _>>()?,
            MeshSelection::Vertices(ids) => {
                let chosen = self.checked_vertices(ids)?;
                all.into_keys().filter(|(a, b)| chosen.contains(a) && chosen.contains(b)).collect()
            }
            MeshSelection::Faces(ids) => {
                let chosen = self.checked_faces(ids)?;
                all.into_iter().filter(|(_, faces)| faces.iter().any(|(f, _)| chosen.contains(f))).map(|(edge, _)| edge).collect()
            }
        };
        if set.is_empty() {
            return Err(MeshFault::NeedEdges);
        }
        Ok(set)
    }

    /// 🎯️ The faces of the selection, ascending: the named faces, or the faces whose whole loop or boundary is selected.
    pub fn faces_of(&self, selection: &MeshSelection) -> Result<Vec<usize>, MeshFault> {
        let faces: Vec<usize> = match selection {
            MeshSelection::All => (0..self.faces.len()).collect(),
            MeshSelection::Faces(ids) => self.checked_faces(ids)?.into_iter().collect(),
            MeshSelection::Vertices(ids) => {
                let chosen = self.checked_vertices(ids)?;
                (0..self.faces.len()).filter(|&f| self.faces[f].loop_of().all(|v| chosen.contains(&v))).collect()
            }
            MeshSelection::Edges(ids) => {
                let chosen: BTreeSet<EdgeKey> = ids.iter().map(|&id| self.edge_key(id)).collect::<Result<_, _>>()?;
                (0..self.faces.len()).filter(|&f| (0..self.faces[f].len()).all(|j| chosen.contains(&key(self.faces[f].vertex(j), self.faces[f].vertex(j + 1))))).collect()
            }
        };
        if faces.is_empty() {
            return Err(if self.faces.is_empty() { MeshFault::Empty } else { MeshFault::NeedFaces });
        }
        Ok(faces)
    }
    //#endregion 🔖️Selection

    //#region 🔖️Edit
    pub fn add_point(&mut self, point: Point, origin: Blend) -> usize {
        self.points.push(point);
        self.origins.push(origin);
        self.points.len() - 1
    }

    /// 🧬️ A copy of vertex `of` at `point`.
    pub fn split_point(&mut self, of: usize, point: Point) -> usize {
        let origin = self.origins[of].clone();
        self.add_point(point, origin)
    }

    /// 🧪️ The corner a fraction `t` of the way from corner `a` to corner `b` of one face, sitting on `vertex`.
    pub fn mix(a: &Corner, b: &Corner, t: f32, vertex: usize) -> Corner {
        Corner { vertex, uv: std::array::from_fn(|i| a.uv[i] + (b.uv[i] - a.uv[i]) * t), from: blend(&[(&a.from, 1.0 - t), (&b.from, t)]), edge: a.edge }
    }

    pub fn push_face(&mut self, corners: Vec<Corner>, smooth: bool, source: u32) -> usize {
        self.faces.push(Face { corners, smooth, flipped: false, source, dirty: true });
        self.faces.len() - 1
    }

    pub fn flip(&mut self, face: usize) {
        let f = &mut self.faces[face];
        let edges: Vec<Option<u32>> = f.corners.iter().map(|c| c.edge).collect();
        let n = edges.len();
        f.corners.reverse();
        for (j, corner) in f.corners.iter_mut().enumerate() {
            corner.edge = edges[(2 * n - 2 - j) % n];
        }
        f.flipped = !f.flipped;
        f.dirty = true;
    }

    /// 🧭️ Marks the faces around moved vertices for normal recomputation.
    pub fn touch(&mut self, vertices: &[usize]) {
        let moved: BTreeSet<usize> = vertices.iter().copied().collect();
        for face in &mut self.faces {
            if face.loop_of().any(|v| moved.contains(&v)) {
                face.dirty = true;
            }
        }
    }

    /// ➗️ Inserts `points` (ordered from `a` to `b`, with their fractions) into the loops of the `adjacent` faces of the edge,
    /// skipping `skip`.
    pub fn split_edge(&mut self, a: usize, b: usize, points: &[(usize, f32)], skip: &BTreeSet<usize>, adjacent: &[usize]) {
        for &index in adjacent {
            if skip.contains(&index) {
                continue;
            }
            let face = &self.faces[index];
            let n = face.len();
            let Some(j) = (0..n).find(|&j| key(face.vertex(j), face.vertex(j + 1)) == key(a, b)) else {
                continue;
            };
            let forward = face.vertex(j) == a;
            let (first, second) = (face.corners[j].clone(), face.corners[(j + 1) % n].clone());
            let mut added: Vec<Corner> = points.iter().map(|&(v, t)| Self::mix(&first, &second, if forward { t } else { 1.0 - t }, v)).collect();
            if !forward {
                added.reverse();
            }
            let face = &mut self.faces[index];
            face.corners.splice(j + 1..j + 1, added);
            face.dirty = true;
        }
    }

    /// ➗️ [`Self::split_edge`] for many edges in one pass: every face loop outside `skip` receives the points of all its split edges.
    pub async fn split_edges(&mut self, fuel: &Fuel, splits: &BTreeMap<EdgeKey, usize>, skip: &BTreeSet<usize>) {
        for index in 0..self.faces.len() {
            fuel.at(index).await;
            if skip.contains(&index) {
                continue;
            }
            let face = &self.faces[index];
            let n = face.len();
            let mut corners = Vec::with_capacity(n);
            for j in 0..n {
                corners.push(face.corners[j].clone());
                let (a, b) = (face.vertex(j), face.vertex(j + 1));
                if let Some(&middle) = splits.get(&key(a, b)) {
                    corners.push(Self::mix(&face.corners[j], &face.corners[(j + 1) % n], 0.5, middle));
                }
            }
            if corners.len() != n {
                let face = &mut self.faces[index];
                face.corners = corners;
                face.dirty = true;
            }
        }
    }

    /// 🧹️ Removes repeated neighbouring vertices and faces that collapsed below three corners.
    pub fn collapse_repeats(&mut self) -> Result<(), MeshFault> {
        for face in &mut self.faces {
            let before = face.corners.len();
            let mut index = 0;
            while face.corners.len() > 1 && index < face.corners.len() {
                let next = (index + 1) % face.corners.len();
                if face.corners[index].vertex == face.corners[next].vertex {
                    face.corners.remove(index);
                } else {
                    index += 1;
                }
            }
            face.dirty |= face.corners.len() != before;
        }
        self.faces.retain(|face| face.corners.len() >= 3);
        for face in &self.faces {
            if face.loop_of().collect::<BTreeSet<_>>().len() != face.len() {
                return Err(MeshFault::NonManifold);
            }
        }
        Ok(())
    }
    //#endregion 🔖️Edit

    //#region 🔖️Build
    /// 🏁️ Builds the result and selects `selection`.
    pub fn finish(self, selection: MeshSelection) -> MeshOperationResult {
        complete(async |fuel: &Fuel| self.finish_stepped(fuel, selection).await)
    }

    pub async fn finish_stepped(self, fuel: &Fuel, selection: MeshSelection) -> MeshOperationResult {
        let base = self.base;
        let (mesh, _) = self.build_stepped(fuel).await?;
        fuel.burn().await;
        if same(base, &mesh) {
            return Err(MeshFault::NoChange);
        }
        Ok(MeshEdit { mesh, selection })
    }

    /// 🏁️ Builds the result and selects the given faces.
    pub fn finish_faces(self, faces: Vec<usize>) -> MeshOperationResult {
        self.finish(MeshSelection::Faces(faces.into_iter().map(|f| FaceId(f as u32)).collect()))
    }

    /// 🏁️ Builds the result and selects the given vertices (ids of this view).
    pub fn finish_vertices(self, vertices: &[usize]) -> MeshOperationResult {
        let base = self.base;
        let (mesh, remap) = self.build()?;
        if same(base, &mesh) {
            return Err(MeshFault::NoChange);
        }
        let ids = vertices.iter().filter_map(|v| remap.get(v).map(|&id| VertexId(id))).collect();
        Ok(MeshEdit { mesh, selection: MeshSelection::Vertices(ids) })
    }

    /// 🏁️ Builds the result and selects the edges between the given vertex pairs.
    pub fn finish_edges(self, edges: &[(usize, usize)]) -> MeshOperationResult {
        let base = self.base;
        let (mesh, remap) = self.build()?;
        if same(base, &mesh) {
            return Err(MeshFault::NoChange);
        }
        let wanted: BTreeSet<EdgeKey> = edges.iter().filter_map(|(a, b)| Some(key(*remap.get(a)? as usize, *remap.get(b)? as usize))).collect();
        let ids = mesh.edge_ids().into_iter().filter(|&id| mesh.edge_endpoints(id).is_ok_and(|(a, b)| wanted.contains(&key(a.0 as usize, b.0 as usize)))).collect();
        Ok(MeshEdit { mesh, selection: MeshSelection::Edges(ids) })
    }

    /// 🏗️ Rebuilds a half-edge mesh, compacting unused vertices; returns the vertex renumbering.
    pub fn build(self) -> Result<(HalfedgeMesh, HashMap<usize, u32>), MeshFault> {
        complete(async |fuel: &Fuel| self.build_stepped(fuel).await)
    }

    pub async fn build_stepped(self, fuel: &Fuel) -> Result<(HalfedgeMesh, HashMap<usize, u32>), MeshFault> {
        if self.faces.len() > MAXIMUM_FACES {
            return Err(MeshFault::TooLarge);
        }
        let mut used: BTreeSet<usize> = BTreeSet::new();
        for (index, face) in self.faces.iter().enumerate() {
            fuel.at(index).await;
            used.extend(face.loop_of());
        }
        let remap: HashMap<usize, u32> = used.iter().enumerate().map(|(new, &old)| (old, new as u32)).collect();
        for (index, &v) in used.iter().enumerate() {
            fuel.at(index).await;
            if self.points[v].iter().any(|c| !c.is_finite() || c.abs() > f64::from(f32::MAX)) {
                return Err(MeshFault::Degenerate);
            }
        }
        let mut uses: HashMap<EdgeKey, (usize, bool)> = HashMap::new();
        for (index, face) in self.faces.iter().enumerate() {
            fuel.at(index).await;
            for j in 0..face.len() {
                let entry = uses.entry(key(face.vertex(j), face.vertex(j + 1))).or_default();
                entry.0 += 1;
                entry.1 |= face.dirty;
            }
        }
        if uses.values().any(|&(count, dirty)| count > 2 && dirty) {
            return Err(MeshFault::NonManifold);
        }
        let mut vertices: Vec<MeshVertex> = used.iter().map(|&v| MeshVertex { position: narrow(self.points[v]), normal: None, halfedge: None }).collect();
        let mut halfedges: Vec<HalfEdge> = Vec::new();
        let mut faces: Vec<MeshFace> = Vec::new();
        let mut corner_sources: Vec<(usize, usize)> = Vec::new();
        let mut edge_sources: Vec<Option<u32>> = Vec::new();
        let mut directed: HashMap<(u32, u32), u32> = HashMap::new();
        for (index, face) in self.faces.iter().enumerate() {
            fuel.at(index).await;
            let n = face.len();
            let start = halfedges.len() as u32;
            for k in 0..n {
                let j = if face.flipped { n - 1 - k } else { k };
                let edge_corner = if face.flipped { (2 * n - 2 - k) % n } else { k };
                let from = remap[&face.corners[j].vertex];
                let to = remap[&face.corners[if face.flipped { (j + n - 1) % n } else { (j + 1) % n }].vertex];
                let id = start + k as u32;
                let mut halfedge = HalfEdge { vertex: from, twin: None, next: start + ((k + 1) % n) as u32, face: Some(index as u32), uv: face.corners[j].uv };
                if let Some(twin) = directed.remove(&(to, from)) {
                    halfedge.twin = Some(twin);
                    halfedges[twin as usize].twin = Some(id);
                } else {
                    directed.insert((from, to), id);
                }
                vertices[from as usize].halfedge = Some(id);
                halfedges.push(halfedge);
                corner_sources.push((index, j));
                edge_sources.push(face.corners[edge_corner].edge);
            }
            faces.push(MeshFace { halfedge: start, smooth: face.smooth, flipped: face.flipped });
        }
        let base = self.base;
        let mut marked = Vec::new();
        for (id, halfedge) in halfedges.iter().enumerate() {
            fuel.at(id).await;
            if halfedge.twin.is_none_or(|twin| id < twin as usize) && [Some(id), halfedge.twin.map(|t| t as usize)].into_iter().flatten().any(|id| edge_sources[id].is_some_and(|h| base.is_uv_seam(EdgeId(h)))) {
                marked.push(id as u32);
            }
        }
        let seams = marked.into_iter().collect();
        let mut carried = Vec::new();
        for (name, attribute) in base.attributes.iter() {
            carried.push((name.clone(), self.carry(fuel, attribute, &used, &corner_sources, &edge_sources).await));
        }
        let attributes = carried.into_iter().collect();
        let mesh = HalfedgeMesh::from_owned_parts(vertices, halfedges, faces, seams, attributes, base.materials.clone(), base.textures.clone());
        let mesh = super::stepping_normals(fuel, mesh).await?;
        Ok((mesh, remap))
    }

    /// 🏷️ One attribute channel for the rebuilt mesh: copied for untouched elements, blended for new ones, normals recomputed
    /// on rewritten faces.
    async fn carry(&self, fuel: &Fuel, attribute: &MeshAttribute, used: &BTreeSet<usize>, corners: &[(usize, usize)], edges: &[Option<u32>]) -> MeshAttribute {
        let mut table = Table { source: attribute, values: Vec::new(), indices: Vec::new(), held: HashMap::new() };
        let normals = attribute.semantic == MeshAttributeSemantic::Normal;
        match attribute.domain {
            MeshAttributeDomain::Vertex => {
                let around = if normals { Some(self.vertex_faces_stepped(fuel).await) } else { None };
                for (index, &v) in used.iter().enumerate() {
                    fuel.at(index).await;
                    match around.as_ref().filter(|around| around[v].iter().any(|&f| self.faces[f].dirty)) {
                        Some(around) => table.push(normal_value(self.average_normal(&around[v]))),
                        None => table.blend(&self.origins[v]),
                    }
                }
            }
            MeshAttributeDomain::Face => {
                for (index, face) in self.faces.iter().enumerate() {
                    fuel.at(index).await;
                    if normals && face.dirty {
                        table.push(normal_value(self.normal(index)));
                    } else {
                        table.blend(&[(face.source, 1.0)]);
                    }
                }
            }
            MeshAttributeDomain::Corner => {
                let around = if normals { Some(self.vertex_faces_stepped(fuel).await) } else { None };
                for (index, &(f, j)) in corners.iter().enumerate() {
                    fuel.at(index).await;
                    let face = &self.faces[f];
                    match around.as_ref().filter(|_| face.dirty) {
                        Some(around) if face.smooth => {
                            let smooth: Vec<usize> = around[face.corners[j].vertex].iter().copied().filter(|&g| self.faces[g].smooth).collect();
                            table.push(normal_value(self.average_normal(&smooth)));
                        }
                        Some(_) => table.push(normal_value(self.normal(f))),
                        None => table.blend(&face.corners[j].from),
                    }
                }
            }
            MeshAttributeDomain::Edge => {
                for (id, source) in edges.iter().enumerate() {
                    fuel.at(id).await;
                    let fallback = self.faces[corners[id].0].corners[corners[id].1].from.first().map_or(0, |&(h, _)| h);
                    table.blend(&[(source.unwrap_or(fallback), 1.0)]);
                }
            }
        }
        MeshAttribute { domain: attribute.domain, semantic: attribute.semantic, interpolation: attribute.interpolation, values: table.values, indices: Some(table.indices) }
    }

    fn average_normal(&self, faces: &[usize]) -> Point {
        unit(faces.iter().fold([0.0; 3], |sum, &f| add(sum, newell(self.faces[f].loop_of().map(|v| self.points[v])))))
    }
    //#endregion 🔖️Build
}

//#region 🔖️Attributes
fn normal_value(normal: Point) -> DslValue {
    let normal = if normal == [0.0; 3] { [0.0, 0.0, 1.0] } else { normal };
    DslValue::Array(normal.into_iter().map(DslValue::float).collect())
}

/// 🧪️ Weighted union of blends.
pub fn blend(parts: &[(&Blend, f32)]) -> Blend {
    let mut out: Blend = Vec::new();
    for (part, weight) in parts {
        for &(source, share) in part.iter() {
            if share * weight <= 0.0 {
                continue;
            }
            match out.iter_mut().find(|(held, _)| *held == source) {
                Some(entry) => entry.1 += share * weight,
                None => out.push((source, share * weight)),
            }
        }
    }
    out
}

struct Table<'a> {
    source: &'a MeshAttribute,
    values: Vec<DslValue>,
    indices: Vec<u32>,
    held: HashMap<u32, u32>,
}

impl Table<'_> {
    fn row(&self, element: u32) -> Option<u32> {
        match &self.source.indices {
            Some(indices) => indices.get(element as usize).copied(),
            None => ((element as usize) < self.source.values.len()).then_some(element),
        }
    }

    fn keep(&mut self, row: u32) {
        let next = self.values.len() as u32;
        let index = *self.held.entry(row).or_insert(next);
        if index == next {
            self.values.push(self.source.values[row as usize].clone());
        }
        self.indices.push(index);
    }

    fn push(&mut self, value: DslValue) {
        self.indices.push(self.values.len() as u32);
        self.values.push(value);
    }

    fn blend(&mut self, from: &[(u32, f32)]) {
        let rows: Vec<(u32, f32)> = from.iter().filter_map(|&(element, weight)| Some((self.row(element)?, weight))).collect();
        let Some(&(heaviest, _)) = rows.iter().max_by(|a, b| a.1.total_cmp(&b.1)) else {
            return match self.source.values.first() {
                Some(_) => self.keep(0),
                None => self.push(DslValue::Null),
            };
        };
        if self.source.interpolation != MeshAttributeInterpolation::Linear || rows.iter().all(|&(row, _)| self.source.values[row as usize] == self.source.values[heaviest as usize]) {
            return self.keep(heaviest);
        }
        let total: f64 = rows.iter().map(|&(_, w)| f64::from(w)).sum();
        let mixed = |component: Option<usize>| -> f64 {
            rows.iter()
                .map(|&(row, w)| {
                    let value = &self.source.values[row as usize];
                    let number = match component {
                        Some(i) => value.as_array().and_then(|a| a.get(i)).and_then(DslValue::as_f64),
                        None => value.as_f64(),
                    };
                    number.unwrap_or(0.0) * f64::from(w) / total
                })
                .sum()
        };
        let value = match self.source.values[heaviest as usize].as_array() {
            Some(array) => {
                let mut tuple: Vec<f64> = (0..array.len()).map(|i| mixed(Some(i))).collect();
                if self.source.semantic == MeshAttributeSemantic::Normal {
                    let length = tuple.iter().map(|v| v * v).sum::<f64>().sqrt();
                    if length > 1e-12 {
                        tuple.iter_mut().for_each(|v| *v /= length);
                    } else {
                        return self.keep(heaviest);
                    }
                }
                DslValue::Array(tuple.into_iter().map(DslValue::float).collect())
            }
            None => DslValue::float(mixed(None)),
        };
        self.push(value);
    }
}

/// ⚖️ Whether two meshes hold the same geometry, shading, UVs and seams.
fn same(a: &HalfedgeMesh, b: &HalfedgeMesh) -> bool {
    let loops = |mesh: &HalfedgeMesh| mesh.polygons();
    a.vertices.len() == b.vertices.len()
        && a.faces.len() == b.faces.len()
        && a.vertices.iter().zip(&b.vertices).all(|(x, y)| x.position == y.position)
        && a.faces.iter().zip(&b.faces).all(|(x, y)| x.smooth == y.smooth && x.flipped == y.flipped)
        && a.halfedges.len() == b.halfedges.len()
        && a.halfedges.iter().zip(&b.halfedges).all(|(x, y)| x.uv == y.uv)
        && a.uv_seams.iter().count() == b.uv_seams.iter().count()
        && loops(a).into_iter().zip(loops(b)).all(|(x, y)| rotated(&x, &y))
}

fn rotated(a: &[u32], b: &[u32]) -> bool {
    a.len() == b.len() && (0..a.len().max(1)).any(|s| (0..a.len()).all(|i| a[(i + s) % a.len()] == b[i]))
}
//#endregion 🔖️Attributes
