//! 🧊️ `Nest3dSnapshot`, the persisted 3D packing problem and its placements. Units are millimetres, kilograms and degrees; z is up.
//! Solver state is never stored here.

use ::semio_framework_schema::ArtifactSchema;
use semio_framework_value_derive::{FromValue, ToValue};
pub use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;
use store::os_store::artifact_child::ArtifactChild;

/// 🪪️ The document schema id.
pub const NEST3D_DOCUMENT_SCHEMA: &str = "s.nest.nest3d";

/// 🎨️ Straight 8-bit RGBA.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

/// 🧱️ Geometry of a part. `meshChild` is a composed `s.stdio.semio@v1/mesh` child.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase")]
pub enum Shape3d {
    Box { width: f64, depth: f64, height: f64 },
    Mesh { positions: Vec<f64>, indices: Vec<u32> },
    MeshChild { child: ArtifactChild<SemioMeshSnapshot> },
}

impl Default for Shape3d {
    fn default() -> Self {
        Self::Box { width: 100.0, depth: 100.0, height: 100.0 }
    }
}

/// 🛢️ Geometry of a container; a cylinder's floor centre is at (radius, radius).
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase")]
pub enum ContainerShape3d {
    Box { width: f64, depth: f64, height: f64 },
    Cylinder { radius: f64, height: f64 },
    Mesh { positions: Vec<f64>, indices: Vec<u32>, #[value(rename = "sourceId")] source_id: String, scale: [f64; 3] },
    MeshChild { child: ArtifactChild<SemioMeshSnapshot>, scale: [f64; 3] },
}

/// 🪪️ Content identity of a serialized inventory row.
pub fn inventory_row_source(row: &impl semio_framework_value::ToValue) -> String {
    let mut hash = semio_framework_hash::Sha256::new();
    hash.update(b"semio.nest.3d.kind.v1\0");
    hash.update(semio_framework_pack_json::to_json_string(row).as_bytes());
    format!("nest3d-kind-v1:{}", semio_framework_hash::hex_lower(&hash.finalize()))
}

/// 🧮️ Identity of every persisted input to a packing operation.
pub fn packing_source(document: &Nest3dSnapshot) -> String {
    fn rows<T: semio_framework_value::ToValue>(hash: &mut semio_framework_hash::Sha256, values: &[T]) {
        hash.update(&(values.len() as u64).to_le_bytes());
        for value in values { hash.update(inventory_row_source(value).as_bytes()); }
    }
    let mut hash = semio_framework_hash::Sha256::new();
    hash.update(b"semio.nest.3d.packing.v1\0");
    hash.update(inventory_row_source(&document.rules).as_bytes());
    rows(&mut hash, &document.parts);
    rows(&mut hash, &document.containers);
    rows(&mut hash, &document.placements);
    rows(&mut hash, &document.waiting_reservations);
    format!("nest3d-packing-v1:{}", semio_framework_hash::hex_lower(&hash.finalize()))
}

/// 🔗️ Sorted source identities of the containers referenced by placements.
pub fn container_sources(document: &Nest3dSnapshot, rows: &[Placement3d]) -> Option<Vec<String>> {
    rows.iter().map(|row| row.container_id.as_str()).collect::<std::collections::BTreeSet<_>>().into_iter().map(|id| document.container(id).map(inventory_row_source)).collect()
}

/// 🔗️ Sorted source identities of the parts referenced by placements.
pub fn part_sources(document: &Nest3dSnapshot, rows: &[Placement3d]) -> Option<Vec<String>> {
    rows.iter().map(|row| row.part_id.as_str()).collect::<std::collections::BTreeSet<_>>().into_iter().map(|id| document.part(id).map(inventory_row_source)).collect()
}

/// 🪪️ Content identity of authored mesh coordinates and triangle indices.
pub fn mesh_source_id(positions: &[f64], indices: &[u32]) -> String {
    let mut hash = semio_framework_hash::Sha256::new();
    hash.update(b"semio.nest3d.container-mesh.v1\0");
    hash.update(&(positions.len() as u64).to_le_bytes());
    for &value in positions { hash.update(&(if value == 0.0 { 0 } else { value.to_bits() }).to_le_bytes()); }
    hash.update(&(indices.len() as u64).to_le_bytes());
    for &index in indices { hash.update(&index.to_le_bytes()); }
    semio_framework_hash::hex_lower(&hash.finalize())
}

/// 📐️ Authored bounds of flat finite xyz coordinates.
pub fn mesh_bounds(positions: &[f64]) -> Option<([f64; 3], [f64; 3])> {
    if positions.is_empty() || positions.len() % 3 != 0 || positions.iter().any(|v| !v.is_finite()) { return None; }
    Some(positions.chunks_exact(3).fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(min, max), p| ([0, 1, 2].map(|i| min[i].min(p[i])), [0, 1, 2].map(|i| max[i].max(p[i])))))
}

/// 📏️ Applies positive absolute scale about the authored lower bound.
pub fn scaled_mesh_positions(positions: &[f64], scale: [f64; 3]) -> Option<Vec<f64>> {
    let (min, max) = mesh_bounds(positions)?;
    if !valid_mesh_scale(min, max, scale) { return None; }
    let output: Vec<_> = positions.iter().enumerate().map(|(i, p)| if scale[i % 3] == 1.0 { *p } else { min[i % 3] + (p - min[i % 3]) * scale[i % 3] }).collect();
    output.iter().all(|v| v.is_finite()).then_some(output)
}

fn valid_mesh_scale(min: [f64; 3], max: [f64; 3], scale: [f64; 3]) -> bool {
    (0..3).all(|i| scale[i].is_finite() && scale[i] > 0.0 && max[i] > min[i] && (scale[i] == 1.0 || ((max[i] - min[i]).is_finite() && (min[i] + (max[i] - min[i]) * scale[i]).is_finite() && min[i] + (max[i] - min[i]) * scale[i] > min[i])))
}

/// 🔺️ Validates transformed geometry with the nesting solid geometry contract.
pub fn valid_mesh_geometry(positions: &[f64], indices: &[u32], scale: [f64; 3]) -> bool {
    if !mesh(positions, indices) { return false; }
    let Some(points) = scaled_mesh_positions(positions, scale) else { return false };
    let vertices: Vec<[f64; 3]> = points.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect();
    let triangles: Vec<[u32; 3]> = indices.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect();
    semio_s_plugin_nest_solid::problem::validate_container_mesh(&vertices, &triangles).is_ok()
}

/// ✊️ Overlays authored axis changes onto a display shape in arrival order.
pub fn overlay_target_axes<const N: usize>(expected: [f64; N], desired: [f64; N], current: [f64; N]) -> [f64; N] {
    std::array::from_fn(|axis| if desired[axis] != expected[axis] { desired[axis] } else { current[axis] })
}

/// 📐️ Applies changed axes only when each still has its expected value.
pub fn merge_target_axes<const N: usize>(expected: [f64; N], desired: [f64; N], current: [f64; N]) -> Option<[f64; N]> {
    for axis in 0..N {
        if desired[axis] != expected[axis] && current[axis] != expected[axis] { return None; }
    }
    Some(overlay_target_axes(expected, desired, current))
}

impl ContainerShape3d {
    /// 📏️ Merges a primitive resize onto a current shape while preserving untouched axes.
    pub fn merge_primitive_resize(expected: &Self, desired: &Self, current: &Self) -> Option<Self> {
        match (expected, desired, current) {
            (Self::Box { width: ew, depth: ed, height: eh }, Self::Box { width: dw, depth: dd, height: dh }, Self::Box { width: cw, depth: cd, height: ch }) => {
                let [width, depth, height] = merge_target_axes([*ew, *ed, *eh], [*dw, *dd, *dh], [*cw, *cd, *ch])?;
                Some(Self::Box { width, depth, height })
            }
            (Self::Cylinder { radius: er, height: eh }, Self::Cylinder { radius: dr, height: dh }, Self::Cylinder { radius: cr, height: ch }) => {
                let [radius, height] = merge_target_axes([*er, *eh], [*dr, *dh], [*cr, *ch])?;
                Some(Self::Cylinder { radius, height })
            }
            _ => None,
        }
    }
    /// ✊️ Overlays primitive axes after the authored head has been checked.
    pub fn overlay_primitive_resize(expected: &Self, desired: &Self, current: &Self) -> Option<Self> {
        match (expected, desired, current) {
            (Self::Box { width: ew, depth: ed, height: eh }, Self::Box { width: dw, depth: dd, height: dh }, Self::Box { width: cw, depth: cd, height: ch }) => {
                let [width, depth, height] = overlay_target_axes([*ew, *ed, *eh], [*dw, *dd, *dh], [*cw, *cd, *ch]);
                Some(Self::Box { width, depth, height })
            }
            (Self::Cylinder { radius: er, height: eh }, Self::Cylinder { radius: dr, height: dh }, Self::Cylinder { radius: cr, height: ch }) => {
                let [radius, height] = overlay_target_axes([*er, *eh], [*dr, *dh], [*cr, *ch]);
                Some(Self::Cylinder { radius, height })
            }
            _ => None,
        }
    }

    /// 🪪️ Identity shared by captured geometry, target edits and history replay.
    pub fn mesh_scale_source(&self) -> Option<(String, [f64; 3])> {
        match self {
            Self::Mesh { source_id, scale, .. } => Some((source_id.clone(), *scale)),
            Self::MeshChild { child, scale } => Some((inventory_row_source(child), *scale)),
            _ => None,
        }
    }

    /// 🪪️ Identifies the target geometry an authored dimension belongs to.
    pub fn dimension_source_witness(&self) -> String {
        match self {
            Self::Box { .. } => "box".into(),
            Self::Cylinder { .. } => "cylinder".into(),
            Self::Mesh { source_id, .. } => format!("mesh:{source_id}"),
            Self::MeshChild { child, .. } => format!("child:{}", inventory_row_source(child)),
        }
    }

    /// 📏️ Applies a guarded scale while retaining the authored mesh source.
    pub fn scale_mesh(&mut self, expected_source_id: &str, expected_scale: [f64; 3], replacement: [f64; 3]) -> bool {
        let scale = match self {
            Self::Mesh { positions, source_id, scale, .. }
                if source_id == expected_source_id && mesh_bounds(positions).is_some_and(|(min, max)| valid_mesh_scale(min, max, replacement)) => scale,
            Self::MeshChild { child, scale }
                if inventory_row_source(child) == expected_source_id && positive(&replacement) => scale,
            _ => return false,
        };
        if *scale != expected_scale { return false; }
        *scale = replacement;
        true
    }
}

impl Default for ContainerShape3d {
    fn default() -> Self {
        Self::Box { width: 1000.0, depth: 1000.0, height: 1000.0 }
    }
}

/// 🚫️ Why a mesh child cannot be used as a solid triangle mesh.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshChildGeometryError {
    Absent,
    WrongType,
    UnsupportedTopology,
    InvalidGeometry,
}

/// 🔺️ Resolves the local child owner into one closed, oriented triangle mesh in its original frame.
pub fn resolve_mesh_child(child: &ArtifactChild<SemioMeshSnapshot>) -> Result<(Vec<[f64; 3]>, Vec<[u32; 3]>), MeshChildGeometryError> {
    let owner = child.local_owner.as_ref().ok_or(MeshChildGeometryError::Absent)?;
    let snapshot = owner.downcast_ref::<SemioMeshSnapshot>().ok_or(MeshChildGeometryError::WrongType)?;
    resolve_mesh_snapshot(snapshot)
}

/// 🕸️ Validates and projects a borrowed Semio mesh snapshot in its authored frame.
pub fn resolve_mesh_snapshot(snapshot: &SemioMeshSnapshot) -> Result<(Vec<[f64; 3]>, Vec<[u32; 3]>), MeshChildGeometryError> {
    use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioTopology, STDIO_SEMIOMESH_DOCUMENT_SCHEMA};
    use std::collections::BTreeMap;
    if snapshot.schema != STDIO_SEMIOMESH_DOCUMENT_SCHEMA { return Err(MeshChildGeometryError::InvalidGeometry); }
    let mut vertices: Vec<[f64; 3]> = Vec::new();
    let mut triangles: Vec<[u32; 3]> = Vec::new();
    for primitive in snapshot.meshes.iter().flat_map(|mesh| &mesh.primitives) {
        let base = u32::try_from(vertices.len()).map_err(|_| MeshChildGeometryError::InvalidGeometry)?;
        let count = primitive.positions.len();
        vertices.extend(primitive.positions.iter().map(|p| [p.x as f64, p.y as f64, p.z as f64]));
        if vertices.iter().skip(base as usize).flatten().any(|v| !v.is_finite()) { return Err(MeshChildGeometryError::InvalidGeometry); }
        let indices: Vec<u32> = if primitive.indices.is_empty() {
            (0..u32::try_from(count).map_err(|_| MeshChildGeometryError::InvalidGeometry)?).collect()
        } else { primitive.indices.clone() };
        if indices.iter().any(|&i| i as usize >= count || base.checked_add(i).is_none()) { return Err(MeshChildGeometryError::InvalidGeometry); }
        let mut push = |a: u32, b: u32, c: u32| triangles.push([base + a, base + b, base + c]);
        match primitive.topology {
            SemioTopology::Triangles if !indices.is_empty() && indices.len() % 3 == 0 => {
                for t in indices.chunks_exact(3) { push(t[0], t[1], t[2]); }
            }
            SemioTopology::TriangleStrip if indices.len() >= 3 => {
                for (i, t) in indices.windows(3).enumerate() {
                    if i % 2 == 0 { push(t[0], t[1], t[2]); } else { push(t[1], t[0], t[2]); }
                }
            }
            SemioTopology::TriangleFan if indices.len() >= 3 => {
                for t in indices[1..].windows(2) { push(indices[0], t[0], t[1]); }
            }
            SemioTopology::Triangles | SemioTopology::TriangleStrip | SemioTopology::TriangleFan => return Err(MeshChildGeometryError::InvalidGeometry),
            _ => return Err(MeshChildGeometryError::UnsupportedTopology),
        }
    }
    if triangles.is_empty() { return Err(MeshChildGeometryError::InvalidGeometry); }
    let mut welded = BTreeMap::new();
    let mut keys = Vec::with_capacity(vertices.len());
    for vertex in &vertices {
        let key = vertex.map(|x| if x == 0.0 { 0 } else { x.to_bits() });
        let next = welded.len();
        keys.push(*welded.entry(key).or_insert(next));
    }
    let mut edges = BTreeMap::<(usize, usize), (u32, i32)>::new();
    let mut volume = 0.0;
    let origin = vertices[triangles[0][0] as usize];
    for &[a, b, c] in &triangles {
        let [a, b, c] = [a as usize, b as usize, c as usize];
        let [x, y, z] = [vertices[a], vertices[b], vertices[c]];
        let u = [y[0]-x[0], y[1]-x[1], y[2]-x[2]];
        let v = [z[0]-x[0], z[1]-x[1], z[2]-x[2]];
        let cross = [u[1]*v[2]-u[2]*v[1], u[2]*v[0]-u[0]*v[2], u[0]*v[1]-u[1]*v[0]];
        if cross.iter().all(|n| *n == 0.0) || cross.iter().any(|n| !n.is_finite()) { return Err(MeshChildGeometryError::InvalidGeometry); }
        volume += (x[0]-origin[0])*cross[0] + (x[1]-origin[1])*cross[1] + (x[2]-origin[2])*cross[2];
        for (from, to) in [(keys[a], keys[b]), (keys[b], keys[c]), (keys[c], keys[a])] {
            if from == to { return Err(MeshChildGeometryError::InvalidGeometry); }
            let edge = edges.entry((from.min(to), from.max(to))).or_default();
            edge.0 += 1;
            edge.1 += if from < to { 1 } else { -1 };
        }
    }
    if !volume.is_finite() || volume == 0.0 || edges.values().any(|&(count, direction)| count != 2 || direction != 0) { return Err(MeshChildGeometryError::InvalidGeometry); }
    Ok((vertices, triangles))
}

/// 🧭️ Which rotations the solver may apply to a part.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum Orientation3d {
    Fixed,
    #[default]
    Upright,
    Quarter,
    List { quaternions: Vec<Vec<f64>> },
    Free,
}

/// 📦️ One part type with its quantity.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Part3d {
    pub id: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub shape: Shape3d,
    pub quantity: u32,
    #[value(default)]
    pub priority: i32,
    #[value(default)]
    pub value: f64,
    #[value(default)]
    pub mass: f64,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub centre_of_mass: Option<Vec<f64>>,
    #[value(default)]
    pub orientation: Orientation3d,
    #[value(default)]
    pub stackable: bool,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub max_load: Option<f64>,
    #[value(default)]
    pub fragile: bool,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub unload_order: Option<u32>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub clearance: Option<f64>,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_container_ids: Vec<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
}

/// 🏷️ Editable metadata independent of a part's shape and quantity.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct PartMetadata3d {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[value(default)]
    pub priority: i32,
    #[value(default)]
    pub value: f64,
    #[value(default)]
    pub mass: f64,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub centre_of_mass: Option<Vec<f64>>,
    #[value(default)]
    pub orientation: Orientation3d,
    #[value(default)]
    pub stackable: bool,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub max_load: Option<f64>,
    #[value(default)]
    pub fragile: bool,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub unload_order: Option<u32>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub clearance: Option<f64>,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_container_ids: Vec<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
}

impl PartMetadata3d {
    /// ✅️ Validates metadata without copying authored geometry.
    pub fn validate(&self) -> Result<(), String> {
        let mut part = Part3d { id: "metadata".into(), shape: Shape3d::Box { width: 1.0, depth: 1.0, height: 1.0 }, ..Default::default() };
        self.apply_to(&mut part);
        part.validate()
    }

    /// 🖊️ Applies metadata while preserving identity, geometry and quantity.
    pub fn apply_to(&self, part: &mut Part3d) {
        part.label.clone_from(&self.label);
        part.priority.clone_from(&self.priority);
        part.value.clone_from(&self.value);
        part.mass.clone_from(&self.mass);
        part.centre_of_mass.clone_from(&self.centre_of_mass);
        part.orientation.clone_from(&self.orientation);
        part.stackable.clone_from(&self.stackable);
        part.max_load.clone_from(&self.max_load);
        part.fragile.clone_from(&self.fragile);
        part.group.clone_from(&self.group);
        part.unload_order.clone_from(&self.unload_order);
        part.clearance.clone_from(&self.clearance);
        part.allowed_container_ids.clone_from(&self.allowed_container_ids);
        part.material.clone_from(&self.material);
        part.color.clone_from(&self.color);
    }
}

impl Part3d {
    /// 🏷️ Captures only editable metadata.
    pub fn metadata(&self) -> PartMetadata3d {
        PartMetadata3d {
            label: self.label.clone(),
            priority: self.priority.clone(),
            value: self.value.clone(),
            mass: self.mass.clone(),
            centre_of_mass: self.centre_of_mass.clone(),
            orientation: self.orientation.clone(),
            stackable: self.stackable.clone(),
            max_load: self.max_load.clone(),
            fragile: self.fragile.clone(),
            group: self.group.clone(),
            unload_order: self.unload_order.clone(),
            clearance: self.clearance.clone(),
            allowed_container_ids: self.allowed_container_ids.clone(),
            material: self.material.clone(),
            color: self.color.clone(),
        }
    }
}


/// 🚧️ An axis-aligned blocked volume inside a container.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct Obstacle {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub width: f64,
    pub depth: f64,
    pub height: f64,
}

impl Obstacle {
    /// ✅️ Admits a finite obstacle with positive dimensions and an identifier.
    pub fn is_valid(&self) -> bool {
        !self.id.is_empty() && [self.x, self.y, self.z].iter().all(|value| value.is_finite())
            && positive(&[self.width, self.depth, self.height])
    }
}

/// 🚪️ The side a container is loaded from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum LoadingSide {
    PlusX,
    MinusX,
    PlusY,
    MinusY,
    #[default]
    Top,
}

/// 🗳️ One container type with its quantity.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Container3d {
    pub id: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub shape: ContainerShape3d,
    #[value(default)]
    pub obstacles: Vec<Obstacle>,
    pub quantity: u32,
    #[value(default)]
    pub cost: f64,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub max_mass: Option<f64>,
    #[value(default)]
    pub wall_clearance: f64,
    #[value(default)]
    pub loading_side: LoadingSide,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<String>,
}

/// 🏷️ Editable target metadata independent of geometry, obstacles and quantity.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct ContainerMetadata3d {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[value(default)]
    pub cost: f64,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub max_mass: Option<f64>,
    #[value(default)]
    pub wall_clearance: f64,
    #[value(default)]
    pub loading_side: LoadingSide,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<String>,
}

impl ContainerMetadata3d {
    /// ✅️ Validates metadata without copying authored geometry.
    pub fn validate(&self) -> Result<(), String> {
        let mut container = Container3d { id: "metadata".into(), shape: ContainerShape3d::Box { width: 1.0, depth: 1.0, height: 1.0 }, ..Default::default() };
        self.apply_to(&mut container);
        container.validate()
    }

    /// 🖊️ Applies metadata while preserving target geometry, obstacles and quantity.
    pub fn apply_to(&self, container: &mut Container3d) {
        container.label.clone_from(&self.label);
        container.cost.clone_from(&self.cost);
        container.max_mass.clone_from(&self.max_mass);
        container.wall_clearance.clone_from(&self.wall_clearance);
        container.loading_side.clone_from(&self.loading_side);
        container.material.clone_from(&self.material);
    }
}

impl Container3d {
    /// 🏷️ Captures only editable target metadata.
    pub fn metadata(&self) -> ContainerMetadata3d {
        ContainerMetadata3d {
            label: self.label.clone(),
            cost: self.cost.clone(),
            max_mass: self.max_mass.clone(),
            wall_clearance: self.wall_clearance.clone(),
            loading_side: self.loading_side.clone(),
            material: self.material.clone(),
        }
    }
}


/// 🎯️ What a run optimises; `MinimiseExtent` is the used height.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum Objective3d {
    MinimiseExtent,
    #[default]
    MinimiseCount,
    MinimiseCost,
    MaximiseValue,
    SubsetSum,
}

/// ⚖️ Largest horizontal offset of the loaded centre of mass from the floor centre.
#[derive(Clone, Copy, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Balance {
    pub max_offset_x: f64,
    pub max_offset_y: f64,
}

/// 📏️ The packing rules of a document.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Rules3d {
    pub clearance: f64,
    pub objective: Objective3d,
    pub min_support_ratio: f64,
    pub gravity: bool,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub balance: Option<Balance>,
    pub lifo_unload: bool,
    pub no_interlocking: bool,
    pub cavity_nesting: bool,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub work_limit: Option<u64>,
    pub seed: u64,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub target_volume: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub search_lanes: Option<u32>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub stall_rounds: Option<u32>,
}

impl Default for Rules3d {
    fn default() -> Self {
        Self { clearance: 0.0, objective: Objective3d::default(), min_support_ratio: 0.8, gravity: true, balance: None, lifo_unload: false, no_interlocking: false, cavity_nesting: false, work_limit: None, seed: 0, target_volume: None, search_lanes: None, stall_rounds: None }
    }
}

/// 📐️ World position of a part: `rotate(q, local) + (x, y, z)`.
#[derive(Clone, Copy, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct Pose3d {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub qx: f64,
    pub qy: f64,
    pub qz: f64,
    pub qw: f64,
}

impl Default for Pose3d {
    fn default() -> Self {
        Self { x: 0.0, y: 0.0, z: 0.0, qx: 0.0, qy: 0.0, qz: 0.0, qw: 1.0 }
    }
}

/// 📍️ One placed copy, keyed by `(partId, copy)`.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Placement3d {
    pub part_id: String,
    pub copy: u32,
    pub container_id: String,
    pub container_copy: u32,
    pub pose: Pose3d,
    pub pinned: bool,
}

/// 🔑️ The key of one placement.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct PlacementKey {
    pub part_id: String,
    pub copy: u32,
}

impl Placement3d {
    /// 🔑️ This placement's key.
    pub fn placement_key(&self) -> PlacementKey {
        PlacementKey { part_id: self.part_id.clone(), copy: self.copy }
    }
}

/// 🧊️ The document.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, ArtifactSchema, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.nest.nest3d")]
pub struct Nest3dSnapshot {
    #[state(artifact)]
    #[value(default)]
    #[child(kind = "s.stdio.semio")]
    pub parts: Vec<Part3d>,
    #[state(artifact)]
    #[value(default)]
    #[child(kind = "s.stdio.semio")]
    pub containers: Vec<Container3d>,
    #[state(artifact)]
    pub rules: Rules3d,
    #[state(artifact)]
    #[value(default)]
    pub placements: Vec<Placement3d>,
    #[state(artifact)]
    #[value(default)]
    pub waiting_reservations: Vec<PlacementKey>,
}

impl Nest3dSnapshot {
    /// 🔤️ The canonical order: parts and containers by id, placements by `(partId, copy)`.
    pub fn canonicalize(&mut self) {
        self.parts.sort_by(|a, b| a.id.cmp(&b.id));
        self.containers.sort_by(|a, b| a.id.cmp(&b.id));
        self.placements.sort_by(|a, b| (&a.part_id, a.copy).cmp(&(&b.part_id, b.copy)));
        self.waiting_reservations.sort();
    }

    /// 🔎️ The part with this id.
    pub fn part(&self, id: &str) -> Option<&Part3d> {
        self.parts.iter().find(|part| part.id == id)
    }

    /// 🔎️ The container with this id.
    pub fn container(&self, id: &str) -> Option<&Container3d> {
        self.containers.iter().find(|container| container.id == id)
    }

    /// 📌️ Whether the given waiting copy is reserved.
    pub fn is_waiting_reserved(&self, key: &PlacementKey) -> bool {
        self.waiting_reservations.binary_search(key).is_ok()
    }

    /// ✅️ Whether a placement names an existing part copy and container copy.
    pub fn admits(&self, placement: &Placement3d) -> bool {
        self.part(&placement.part_id).is_some_and(|part| placement.copy < part.quantity) && self.container(&placement.container_id).is_some_and(|container| placement.container_copy < container.quantity)
    }

    /// 🧾️ The first reason this document is not well formed.
    pub fn validate(&self) -> Result<(), String> {
        fn unique<'a>(ids: impl Iterator<Item = &'a String>, what: &str) -> Result<(), String> {
            let mut seen = std::collections::BTreeSet::new();
            for id in ids {
                if !seen.insert(id) {
                    return Err(format!("duplicate {what} \"{id}\""));
                }
            }
            Ok(())
        }
        unique(self.parts.iter().map(|part| &part.id), "part")?;
        unique(self.containers.iter().map(|container| &container.id), "container")?;
        self.parts.iter().try_for_each(Part3d::validate)?;
        self.containers.iter().try_for_each(Container3d::validate)?;
        self.rules.validate()?;
        let mut keys = std::collections::BTreeSet::new();
        for placement in &self.placements {
            if !keys.insert(placement.placement_key()) || !self.admits(placement) {
                return Err(format!("placement {}#{} is duplicate or names a missing part or container copy", placement.part_id, placement.copy));
            }
            placement.pose.validate()?;
        }
        validate_waiting_reservations(&self.parts, &self.placements, &self.waiting_reservations)
    }
}

/// 🧷️ Validates the canonical reservation roster against the available and placed copies.
pub fn validate_waiting_reservations(parts: &[Part3d], placements: &[Placement3d], reservations: &[PlacementKey]) -> Result<(), String> {
    if reservations.is_empty() { return Ok(()); }
    if reservations.windows(2).any(|pair| pair[0] >= pair[1]) {
        return Err("reservations must be unique and sorted".into());
    }
    let counts: std::collections::BTreeMap<_, _> = parts.iter().map(|part| (part.id.as_str(), part.quantity)).collect();
    if let Some(key) = reservations.iter().find(|key| counts.get(key.part_id.as_str()).is_none_or(|&count| key.copy >= count)) {
        return Err(format!("reservation {}#{} names a missing copy", key.part_id, key.copy));
    }
    if let Some(row) = placements.iter().find(|row| reservations.binary_search_by(|key|
        (key.part_id.as_str(), key.copy).cmp(&(row.part_id.as_str(), row.copy))
    ).is_ok()) {
        return Err(format!("reservation {}#{} also has a placement", row.part_id, row.copy));
    }
    Ok(())
}

fn positive(values: &[f64]) -> bool {
    values.iter().all(|value| value.is_finite() && *value > 0.0)
}

fn non_negative(values: &[f64]) -> bool {
    values.iter().all(|value| value.is_finite() && *value >= 0.0)
}

fn mesh(positions: &[f64], indices: &[u32]) -> bool {
    positions.len() % 3 == 0 && indices.len() % 3 == 0 && !indices.is_empty() && positions.iter().all(|value| value.is_finite()) && indices.iter().all(|index| (*index as usize) < positions.len() / 3)
}

impl Part3d {
    /// ✅️ Whether the part's own fields are well formed.
    pub fn validate(&self) -> Result<(), String> {
        let shape = match &self.shape {
            Shape3d::Box { width, depth, height } => positive(&[*width, *depth, *height]),
            Shape3d::Mesh { positions, indices } => mesh(positions, indices),
            Shape3d::MeshChild { child } => !child.child_id.is_empty(),
        };
        let orientation = match &self.orientation {
            Orientation3d::List { quaternions } => !quaternions.is_empty() && quaternions.iter().all(|q| q.len() == 4 && q.iter().all(|v| v.is_finite())),
            _ => true,
        };
        let numbers = non_negative(&[self.mass, self.clearance.unwrap_or(0.0), self.max_load.unwrap_or(0.0)]) && self.value.is_finite() && self.centre_of_mass.as_ref().is_none_or(|c| c.len() == 3 && c.iter().all(|v| v.is_finite()));
        (!self.id.is_empty() && shape && orientation && numbers).then_some(()).ok_or_else(|| format!("part \"{}\" is not well formed", self.id))
    }
}

impl Container3d {
    /// 🔒️ Admits a mesh scale against the exact authored reference and expected scale.
    pub fn accepts_mesh_scale(&self, source_id: &str, expected: [f64; 3], replacement: [f64; 3]) -> bool {
        if self.shape.mesh_scale_source().is_none_or(|(source, scale)| source != source_id || scale != expected) || self.validate().is_err() {
            return false;
        }
        match &self.shape {
            ContainerShape3d::Mesh { positions, indices, .. } => valid_mesh_geometry(positions, indices, replacement),
            ContainerShape3d::MeshChild { .. } => positive(&replacement),
            _ => false,
        }
    }

    /// ✅️ Whether the container's own fields are well formed.
    pub fn validate(&self) -> Result<(), String> {
        self.validate_with_shape(&self.shape)
    }

    /// 🛢️ Validates proposed geometry against the current target metadata and obstacles.
    pub fn validate_with_shape(&self, shape: &ContainerShape3d) -> Result<(), String> {
        let shape = match shape {
            ContainerShape3d::Box { width, depth, height } => positive(&[*width, *depth, *height]),
            ContainerShape3d::Cylinder { radius, height } => positive(&[*radius, *height]),
            ContainerShape3d::Mesh { positions, indices, source_id, scale } => *source_id == mesh_source_id(positions, indices) && valid_mesh_geometry(positions, indices, *scale),
            ContainerShape3d::MeshChild { child, scale } => !child.child_id.is_empty() && positive(scale),
        };
        let mut obstacle_ids = std::collections::BTreeSet::new();
        let obstacles = self.obstacles.iter().all(|row| row.is_valid() && obstacle_ids.insert(&row.id));
        let numbers = non_negative(&[self.cost, self.wall_clearance, self.max_mass.unwrap_or(0.0)]);
        (!self.id.is_empty() && shape && obstacles && numbers).then_some(()).ok_or_else(|| format!("container \"{}\" is not well formed", self.id))
    }
}

impl Rules3d {
    /// ✅️ Whether the rules are well formed.
    pub fn validate(&self) -> Result<(), String> {
        let balance = self.balance.is_none_or(|b| non_negative(&[b.max_offset_x, b.max_offset_y]));
        if self.target_volume.is_some_and(|v| !v.is_finite() || v <= 0.0) || (self.objective == Objective3d::SubsetSum && self.target_volume.is_none()) {
            return Err("Subset sum needs a positive target volume".to_string());
        }
        let search = self.search_lanes.is_none_or(|n| (1..=16).contains(&n)) && self.stall_rounds.is_none_or(|n| (1..=10_000).contains(&n));
        (non_negative(&[self.clearance]) && (0.0..=1.0).contains(&self.min_support_ratio) && balance && search).then_some(()).ok_or_else(|| "rules are not well formed".to_string())
    }
}

impl Pose3d {
    /// ✅️ Finite coordinates and a unit quaternion.
    pub fn validate(&self) -> Result<(), String> {
        let norm = self.qx * self.qx + self.qy * self.qy + self.qz * self.qz + self.qw * self.qw;
        ([self.x, self.y, self.z].iter().all(|v| v.is_finite()) && (norm - 1.0).abs() < 1e-6).then_some(()).ok_or_else(|| "pose is not finite with a unit quaternion".to_string())
    }
}

macro_rules! mesh_child_field {
    ($($row:ty => $shape:ty),*) => {$(
        /// 🧸️ Projects the row through its shape.
        impl semio_framework_schema_composition::ChildFieldRefs for $row {
            const MANY: bool = false;
            fn visit_child_field<'a, V: semio_framework_schema_composition::ChildRefVisitor<'a>>(&'a self, slot: &'static str, visitor: &mut V) -> Result<(), V::Error> {
                visitor.step()?;
                semio_framework_schema_composition::ChildFieldRefs::visit_child_field(&self.shape, slot, visitor)
            }
        }
        /// 🧸️ Only a `meshChild` shape owns a child identity.
        impl semio_framework_schema_composition::ChildFieldRefs for $shape {
            const MANY: bool = false;
            fn visit_child_field<'a, V: semio_framework_schema_composition::ChildRefVisitor<'a>>(&'a self, slot: &'static str, visitor: &mut V) -> Result<(), V::Error> {
                visitor.step()?;
                match self {
                    Self::MeshChild { child, .. } => semio_framework_schema_composition::ChildFieldRefs::visit_child_field(child, slot, visitor),
                    _ => Ok(()),
                }
            }
        }
        /// 👁️ Admits the row's mesh child into the captured source.
        impl<R: semio_framework_schema_composition::ChildReadSource> semio_framework_schema_composition::ChildFieldReadAdmission<R> for $row {
            fn admit_child_field(&self, slot: &'static str, source: &mut R) -> Result<(), R::Error> {
                source.step()?;
                semio_framework_schema_composition::ChildFieldReadAdmission::admit_child_field(&self.shape, slot, source)
            }
        }
        /// 👁️ Retains the exact mesh snapshot type at the source admission.
        impl<R: semio_framework_schema_composition::ChildReadSource> semio_framework_schema_composition::ChildFieldReadAdmission<R> for $shape {
            fn admit_child_field(&self, slot: &'static str, source: &mut R) -> Result<(), R::Error> {
                source.step()?;
                if let Self::MeshChild { child, .. } = self {
                    source.step()?;
                    source.child::<SemioMeshSnapshot>(slot, semio_framework_schema_composition::ChildRefFields { child_id: &child.child_id, artifact_id: &child.target.artifact_id, artifact_kind: &child.target.dialect.artifact_kind, standard: &child.target.dialect.standard, subset: &child.target.dialect.subset })?;
                }
                Ok(())
            }
        }
    )*};
}

mesh_child_field!(Part3d => Shape3d, Container3d => ContainerShape3d);

impl semio_os_kernel::list_delta::Keyed for Part3d {
    type Key = String;
    fn key(&self) -> String {
        self.id.clone()
    }
}

impl semio_os_kernel::list_delta::Keyed for Container3d {
    type Key = String;
    fn key(&self) -> String {
        self.id.clone()
    }
}

impl semio_os_kernel::list_delta::Keyed for PlacementKey {
    type Key = String;
    fn key(&self) -> String { format!("{}#{}", self.part_id, self.copy) }
}

impl semio_os_kernel::list_delta::Keyed for Placement3d {
    type Key = String;
    fn key(&self) -> String {
        format!("{}#{}", self.part_id, self.copy)
    }
}

#[cfg(test)]
#[path = "🧪️mesh-child.rs"]
mod mesh_child_tests;

#[cfg(test)]
#[path = "🧪️mesh-scale.rs"]
mod mesh_scale_tests;
