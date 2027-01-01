//! 🧮️ `Nest3dSnapshot` to the spatial engine and back. Documents place a box by its minimum corner and write
//! quaternions `[x, y, z, w]`; the engine centres boxes on their origin and writes `[w, x, y, z]`. Parts and
//! containers are numbered in ascending id order, so one document always compiles to the same problem.

use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_nest_3d_mut_any::schema::snapshot::*;
use semio_s_plugin_nest_spatial::math::{add, matrix, rotate, sub, Quat, IDENTITY, V3};
use semio_s_plugin_nest_spatial::{
    Balance, ContainerShape, Hold, InstanceId, LoadingSide as EngineSide, Obstacle as EngineObstacle, OrientationPolicy, ProblemMapping, SpatialContainer, SpatialObjective, SpatialPart, SpatialPlacement, SpatialPose, SpatialProblem, SpatialRules,
    SpatialShape, StockId, Violation,
};
use std::collections::{BTreeMap, BTreeSet};

#[path = "🪆️children/🦀️.rs"]
pub mod children;
use children::CapturedLinkedMeshes;

/// 📏️ Largest difference in millimetres or quaternion components at which two poses are the same.
pub const POSE_EPSILON: f64 = 1e-6;

const SNAP: f64 = 1e9;

/// 🪆️ The inventory slot containing a linked mesh.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LinkedMeshSlot { Part, Container }

/// 🕸️ Local vertex and triangle data from a captured child.
pub type LinkedMesh<'a> = (&'a [f64], &'a [u32]);
type MeshResolver<'a> = dyn Fn(LinkedMeshSlot, &str) -> Option<LinkedMesh<'a>> + 'a;

fn captured_mesh(input: Option<LinkedMesh<'_>>) -> Result<(Vec<V3>, Vec<[u32; 3]>), MeshChildGeometryError> {
    let (positions, indices) = input.ok_or(MeshChildGeometryError::Absent)?;
    if positions.is_empty() || indices.is_empty() || positions.len() % 3 != 0 || indices.len() % 3 != 0 || positions.iter().any(|value| !value.is_finite()) || indices.iter().any(|index| *index as usize >= positions.len() / 3) {
        return Err(MeshChildGeometryError::InvalidGeometry);
    }
    Ok(mesh(positions, indices))
}

/// 🛑️ Why a document has no engine problem.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Nest3dProblemError {
    /// 🧸️ A part or container whose composed mesh child has not been loaded into the document.
    MeshChild { id: String, container: bool, cause: MeshChildGeometryError },
    /// 🛑️ An inline target mesh has an invalid transform.
    InvalidMesh { id: String },
}

impl Nest3dProblemError {
    /// 🔤️ Stable identifier.
    pub const fn id(&self) -> &'static str {
        match self {
            Self::MeshChild { .. } => "mesh-child",
            Self::InvalidMesh { .. } => "invalid-mesh",
        }
    }
}

/// 🚨️ One broken rule in document terms.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct Nest3dViolation {
    pub kind: String,
    pub instances: Vec<PlacementKey>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub container_id: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub container_copy: Option<u32>,
}

/// 🗺️ A compiled problem with the maps between document ids and engine indices.
#[derive(Clone, Debug, PartialEq)]
pub struct Nest3dProblem {
    problem: SpatialProblem,
    parts: Vec<(String, u32)>,
    containers: Vec<(String, u32)>,
    offsets: Vec<V3>,
}

/// 🧵️ Retains a document while its target and part kinds are converted between solver turns.
pub struct Nest3dProblemPreparation {
    document: std::sync::Arc<Nest3dSnapshot>,
    parts: Vec<usize>,
    containers: Vec<usize>,
    groups: Vec<String>,
    container_ids: Vec<(String, u32)>,
    compiled_parts: Vec<SpatialPart>,
    compiled_containers: Vec<SpatialContainer>,
}

impl Nest3dProblemPreparation {
    /// 🆕️ Captures the exact document and deterministic kind order.
    pub fn new(document: std::sync::Arc<Nest3dSnapshot>) -> Self {
        let mut parts: Vec<_> = (0..document.parts.len()).collect();
        parts.sort_by(|&a, &b| document.parts[a].id.cmp(&document.parts[b].id));
        let mut containers: Vec<_> = (0..document.containers.len()).collect();
        containers.sort_by(|&a, &b| document.containers[a].id.cmp(&document.containers[b].id));
        let groups = parts.iter().filter_map(|&i| document.parts[i].group.as_ref()).cloned().collect::<BTreeSet<_>>().into_iter().collect();
        let container_ids = containers.iter().map(|&i| (document.containers[i].id.clone(), document.containers[i].quantity)).collect();
        Self { document, parts, containers, groups, container_ids, compiled_parts: Vec::new(), compiled_containers: Vec::new() }
    }

    /// 📊️ Converted and total authored kinds.
    pub fn progress(&self) -> (u64, u64) {
        ((self.compiled_parts.len() + self.compiled_containers.len()) as u64, (self.parts.len() + self.containers.len()) as u64)
    }

    /// ⏭️ Converts one kind, preserving captured child authority and error order.
    pub fn advance(&mut self, children: Option<&CapturedLinkedMeshes>) -> Result<bool, Nest3dProblemError> {
        if self.compiled_containers.len() < self.containers.len() {
            let source = &self.document.containers[self.containers[self.compiled_containers.len()]];
            let resolve = |_: LinkedMeshSlot, _: &str| match (&source.shape, children) {
                (ContainerShape3d::MeshChild { child, .. }, Some(children)) => children.get(LinkedMeshSlot::Container, child).map(|mesh| (mesh.positions.as_slice(), mesh.indices.as_slice())),
                _ => None,
            };
            self.compiled_containers.push(container(source, children.map(|_| &resolve as &MeshResolver<'_>))?);
        } else if self.compiled_parts.len() < self.parts.len() {
            let source = &self.document.parts[self.parts[self.compiled_parts.len()]];
            let resolve = |_: LinkedMeshSlot, _: &str| match (&source.shape, children) {
                (Shape3d::MeshChild { child }, Some(children)) => children.get(LinkedMeshSlot::Part, child).map(|mesh| (mesh.positions.as_slice(), mesh.indices.as_slice())),
                _ => None,
            };
            let groups: Vec<_> = self.groups.iter().collect();
            self.compiled_parts.push(part(source, &groups, &self.container_ids, children.map(|_| &resolve as &MeshResolver<'_>))?);
        }
        Ok(self.progress().0 == self.progress().1)
    }

    /// 🏁️ Produces the same document-to-engine mapping after every kind has converted.
    pub fn finish(self) -> Option<Nest3dProblem> {
        if self.progress().0 != self.progress().1 { return None; }
        let rules = rules(&self.document.rules, &self.compiled_containers);
        let parts = self.parts.iter().map(|&i| (self.document.parts[i].id.clone(), self.document.parts[i].quantity)).collect();
        let offsets = self.parts.iter().map(|&i| local_offset(&self.document.parts[i].shape)).collect();
        Some(Nest3dProblem { problem: SpatialProblem { parts: self.compiled_parts, containers: self.compiled_containers, rules }, parts, containers: self.container_ids, offsets })
    }
}

fn mesh(positions: &[f64], indices: &[u32]) -> (Vec<V3>, Vec<[u32; 3]>) {
    (positions.chunks_exact(3).map(|v| [v[0], v[1], v[2]]).collect(), indices.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect())
}

/// 🎯️ The engine's local origin in the document's local frame.
fn local_offset(shape: &Shape3d) -> V3 {
    match shape {
        Shape3d::Box { width, depth, height } => [width / 2.0, depth / 2.0, height / 2.0],
        _ => [0.0; 3],
    }
}

fn orientations(orientation: &Orientation3d) -> OrientationPolicy {
    match orientation {
        Orientation3d::Fixed => OrientationPolicy::Fixed,
        Orientation3d::Upright => OrientationPolicy::Upright,
        Orientation3d::Quarter => OrientationPolicy::Quarter,
        Orientation3d::List { quaternions } => OrientationPolicy::List(quaternions.iter().filter_map(|q| <[f64; 4]>::try_from(q.as_slice()).ok()).map(|[x, y, z, w]| [w, x, y, z]).collect()),
        Orientation3d::Free => OrientationPolicy::Free,
    }
}

fn part(source: &Part3d, groups: &[&String], containers: &[(String, u32)], capture: Option<&MeshResolver<'_>>) -> Result<SpatialPart, Nest3dProblemError> {
    let shape = match &source.shape {
        Shape3d::Box { width, depth, height } => SpatialShape::Box { size: [*width, *depth, *height] },
        Shape3d::Mesh { positions, indices } => {
            let (vertices, triangles) = mesh(positions, indices);
            SpatialShape::Mesh { vertices, triangles }
        }
        Shape3d::MeshChild { child } => {
            let geometry = match capture {
                Some(capture) => captured_mesh(capture(LinkedMeshSlot::Part, &source.id)),
                None => resolve_mesh_child(child),
            };
            let (vertices, triangles) = geometry.map_err(|cause| Nest3dProblemError::MeshChild { id: source.id.clone(), container: false, cause })?;
            SpatialShape::Mesh { vertices, triangles }
        },
    };
    let offset = local_offset(&source.shape);
    let mut out = SpatialPart::new(shape, source.quantity);
    out.priority = source.priority;
    out.value = source.value;
    out.mass = source.mass;
    out.centre_of_mass = source.centre_of_mass.as_ref().and_then(|c| <V3>::try_from(c.as_slice()).ok()).map(|c| sub(c, offset));
    out.orientations = orientations(&source.orientation);
    out.stackable = source.stackable;
    out.max_load = source.max_load;
    out.fragile = source.fragile;
    out.group = source.group.as_ref().and_then(|group| groups.binary_search(&group).ok()).map(|index| index as u32);
    out.stop = source.unload_order;
    out.clearance = source.clearance.unwrap_or(0.0);
    let allowed: Vec<u32> = containers.iter().enumerate().filter(|(_, (id, _))| source.allowed_container_ids.contains(id)).map(|(index, _)| index as u32).collect();
    out.containers = if allowed.is_empty() && !source.allowed_container_ids.is_empty() { vec![u32::MAX] } else { allowed };
    Ok(out)
}

fn container(source: &Container3d, capture: Option<&MeshResolver<'_>>) -> Result<SpatialContainer, Nest3dProblemError> {
    let shape = match &source.shape {
        ContainerShape3d::Box { width, depth, height } => ContainerShape::Box { size: [*width, *depth, *height] },
        ContainerShape3d::Cylinder { radius, height } => ContainerShape::Cylinder { radius: *radius, height: *height },
        ContainerShape3d::Mesh { positions, indices, scale, .. } => {
            let positions = scaled_mesh_positions(positions, *scale).ok_or_else(|| Nest3dProblemError::InvalidMesh { id: source.id.clone() })?;
            let (vertices, triangles) = mesh(&positions, indices);
            ContainerShape::Mesh { vertices, triangles }
        }
        ContainerShape3d::MeshChild { child, scale } => {
            let geometry = match capture {
                Some(capture) => captured_mesh(capture(LinkedMeshSlot::Container, &source.id)),
                None => resolve_mesh_child(child),
            };
            let (vertices, triangles) = geometry.map_err(|cause| Nest3dProblemError::MeshChild { id: source.id.clone(), container: true, cause })?;
            let positions: Vec<_> = vertices.into_iter().flatten().collect();
            let positions = scaled_mesh_positions(&positions, *scale).ok_or_else(|| Nest3dProblemError::InvalidMesh { id: source.id.clone() })?;
            let vertices = positions.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect();
            ContainerShape::Mesh { vertices, triangles }
        },
    };
    let mut out = SpatialContainer::new(shape, source.quantity);
    out.obstacles = source.obstacles.iter().map(|o| EngineObstacle { shape: SpatialShape::Box { size: [o.width, o.depth, o.height] }, position: [o.x + o.width / 2.0, o.y + o.depth / 2.0, o.z + o.height / 2.0], rotation: IDENTITY }).collect();
    out.cost = source.cost;
    out.max_mass = source.max_mass;
    out.wall_clearance = source.wall_clearance;
    out.loading_side = match source.loading_side {
        LoadingSide::Top => EngineSide::Top,
        LoadingSide::PlusX => EngineSide::PositiveX,
        LoadingSide::MinusX => EngineSide::NegativeX,
        LoadingSide::PlusY => EngineSide::PositiveY,
        LoadingSide::MinusY => EngineSide::NegativeY,
    };
    Ok(out)
}

/// 📐️ Width and depth of a container.
fn footprint(shape: &ContainerShape) -> [f64; 2] {
    match shape {
        ContainerShape::Box { size } => [size[0], size[1]],
        ContainerShape::Cylinder { radius, .. } => [2.0 * radius, 2.0 * radius],
        ContainerShape::Mesh { vertices, .. } => [0, 1].map(|axis| vertices.iter().map(|v| v[axis]).fold(f64::NEG_INFINITY, f64::max) - vertices.iter().map(|v| v[axis]).fold(f64::INFINITY, f64::min)),
    }
}

/// ⚖️ The document limits offsets in millimetres, the engine in fractions of a container: the largest container
/// decides, so no container may exceed the document's offset.
fn balance(limit: semio_s_artifact_nest_3d_mut_any::schema::snapshot::Balance, containers: &[SpatialContainer]) -> Option<Balance> {
    let largest = containers.iter().map(|c| footprint(&c.shape)).fold([0.0_f64; 2], |a, b| [a[0].max(b[0]), a[1].max(b[1])]);
    (largest[0] > 0.0 && largest[1] > 0.0).then(|| Balance { x: limit.max_offset_x / largest[0], y: limit.max_offset_y / largest[1] })
}

fn rules(source: &Rules3d, containers: &[SpatialContainer]) -> SpatialRules {
    SpatialRules {
        clearance: source.clearance,
        objective: match source.objective {
            Objective3d::MinimiseExtent => SpatialObjective::MinimiseHeight,
            Objective3d::MinimiseCount => SpatialObjective::MinimiseContainers,
            Objective3d::MinimiseCost => SpatialObjective::MinimiseCost,
            Objective3d::MaximiseValue => SpatialObjective::MaximiseValue,
            Objective3d::SubsetSum => SpatialObjective::SubsetSum,
        },
        min_support: source.min_support_ratio,
        gravity: source.gravity,
        balance: source.balance.and_then(|limit| balance(limit, containers)),
        unload_order: source.lifo_unload,
        no_interlocking: source.no_interlocking,
        cavities: source.cavity_nesting,
        work_limit: source.work_limit,
        target_volume: source.target_volume,
        search_lanes: source.search_lanes.unwrap_or(SpatialRules::default().search_lanes),
        stall_rounds: source.stall_rounds.unwrap_or(SpatialRules::default().stall_rounds),
    }
}

fn snapped(value: f64) -> f64 {
    let rounded = (value * SNAP).round() / SNAP;
    if rounded == 0.0 {
        0.0
    } else {
        rounded
    }
}

fn rotation(pose: &Pose3d) -> Quat {
    [pose.qw, pose.qx, pose.qy, pose.qz]
}

/// 🟰️ Whether two rows put a copy in the same place; a quaternion and its negation are the same turn.
pub fn same_pose(a: &Placement3d, b: &Placement3d) -> bool {
    let close = |x: f64, y: f64| (x - y).abs() < POSE_EPSILON;
    let dot: f64 = rotation(&a.pose).iter().zip(rotation(&b.pose)).map(|(x, y)| x * y).sum();
    a.container_id == b.container_id && a.container_copy == b.container_copy && close(a.pose.x, b.pose.x) && close(a.pose.y, b.pose.y) && close(a.pose.z, b.pose.z) && close(dot.abs(), 1.0)
}

impl Nest3dProblem {
    /// 🆕️ Compiles a document; the engine still judges whether the problem can be solved.
    pub fn new(document: &Nest3dSnapshot) -> Result<Self, Nest3dProblemError> {
        Self::compile(document, None)
    }

    /// 🪆️ Compiles against exactly the child content captured with this request.
    pub fn with_child_content(document: &Nest3dSnapshot, children: &semio_plugin::ChildContentView) -> Result<Self, Nest3dProblemError> {
        Self::with_captured_meshes(document, &CapturedLinkedMeshes::capture(document, children))
    }

    /// 🧱️ Reuses validated child meshes while rebinding to the current authored inventory and rules.
    pub fn with_captured_meshes(document: &Nest3dSnapshot, children: &CapturedLinkedMeshes) -> Result<Self, Nest3dProblemError> {
        let parts: BTreeMap<_, _> = document.parts.iter().filter_map(|part| {
            let Shape3d::MeshChild { child } = &part.shape else { return None };
            children.get(LinkedMeshSlot::Part, child).map(|mesh| (part.id.as_str(), mesh))
        }).collect();
        let containers: BTreeMap<_, _> = document.containers.iter().filter_map(|container| {
            let ContainerShape3d::MeshChild { child, .. } = &container.shape else { return None };
            children.get(LinkedMeshSlot::Container, child).map(|mesh| (container.id.as_str(), mesh))
        }).collect();
        Self::with_linked_meshes(document, |slot, id| {
            match slot { LinkedMeshSlot::Part => parts.get(id), LinkedMeshSlot::Container => containers.get(id) }
                .map(|mesh| (mesh.positions.as_slice(), mesh.indices.as_slice()))
        })
    }

    /// 📎️ Compiles against one captured child view. The resolver is authoritative for linked geometry.
    pub fn with_linked_meshes<'a>(document: &Nest3dSnapshot, capture: impl Fn(LinkedMeshSlot, &str) -> Option<LinkedMesh<'a>> + 'a) -> Result<Self, Nest3dProblemError> {
        Self::compile(document, Some(&capture))
    }

    fn compile(document: &Nest3dSnapshot, capture: Option<&MeshResolver<'_>>) -> Result<Self, Nest3dProblemError> {
        let mut parts: Vec<&Part3d> = document.parts.iter().collect();
        parts.sort_by(|a, b| a.id.cmp(&b.id));
        let mut containers: Vec<&Container3d> = document.containers.iter().collect();
        containers.sort_by(|a, b| a.id.cmp(&b.id));
        let groups: Vec<&String> = parts.iter().filter_map(|part| part.group.as_ref()).collect::<BTreeSet<_>>().into_iter().collect();
        let container_ids: Vec<(String, u32)> = containers.iter().map(|c| (c.id.clone(), c.quantity)).collect();
        let compiled: Vec<SpatialContainer> = containers.iter().map(|c| container(c, capture)).collect::<Result<_, _>>()?;
        let problem = SpatialProblem {
            parts: parts.iter().map(|source| part(source, &groups, &container_ids, capture)).collect::<Result<_, _>>()?,
            rules: rules(&document.rules, &compiled),
            containers: compiled,
        };
        Ok(Self { problem, offsets: parts.iter().map(|part| local_offset(&part.shape)).collect(), parts: parts.iter().map(|part| (part.id.clone(), part.quantity)).collect(), containers: container_ids })
    }

    /// 📋️ The engine problem.
    pub fn problem(&self) -> &SpatialProblem {
        &self.problem
    }

    /// ⏱️ Keeps the compiled problem's budget in sync after a resident solver accepts a tuning edit.
    pub fn set_search_budget(&mut self, work_limit: Option<u64>, stall_rounds: u32) {
        self.problem.rules.work_limit = work_limit;
        self.problem.rules.stall_rounds = stall_rounds;
    }

    /// 🔀️ Where each part and container index of this problem lies in `next`, matched by id.
    pub fn mapping(&self, next: &Self) -> ProblemMapping {
        let renumber = |old: &[(String, u32)], new: &[(String, u32)]| old.iter().map(|(id, _)| new.binary_search_by(|(other, _)| other.cmp(id)).ok().map(|index| index as u32)).collect();
        ProblemMapping { parts: renumber(&self.parts, &next.parts), stock: renumber(&self.containers, &next.containers) }
    }

    /// 🧩️ The engine identity of an existing part copy.
    pub fn instance(&self, key: &PlacementKey) -> Option<InstanceId> {
        let index = self.parts.binary_search_by(|(id, _)| id.cmp(&key.part_id)).ok()?;
        (key.copy < self.parts[index].1).then(|| InstanceId::new(index as u32, key.copy))
    }

    /// 🔑️ The document key of an engine instance.
    pub fn key(&self, instance: InstanceId) -> Option<PlacementKey> {
        self.parts.get(instance.part as usize).map(|(id, _)| PlacementKey { part_id: id.clone(), copy: instance.copy })
    }

    /// 🔑️ The sorted keys of engine instances.
    pub fn keys(&self, instances: &[InstanceId]) -> Vec<PlacementKey> {
        let mut keys: Vec<PlacementKey> = instances.iter().filter_map(|instance| self.key(*instance)).collect();
        keys.sort();
        keys
    }

    /// 📦️ The engine identity of an existing container copy.
    pub fn stock(&self, container_id: &str, copy: u32) -> Option<StockId> {
        let index = self.containers.binary_search_by(|(id, _)| id.as_str().cmp(container_id)).ok()?;
        (copy < self.containers[index].1).then(|| StockId::new(index as u32, copy))
    }

    /// 📐️ A document pose in the engine's frame.
    fn engine_pose(&self, part: u32, pose: &Pose3d) -> SpatialPose {
        let turn = rotation(pose);
        SpatialPose { position: add([pose.x, pose.y, pose.z], rotate(&matrix(turn), self.offsets[part as usize])), rotation: turn }
    }

    /// ➡️ A row as the engine reads it; `None` when it names something the document does not have.
    pub fn engine_placement(&self, row: &Placement3d) -> Option<SpatialPlacement> {
        let instance = self.instance(&row.placement_key())?;
        let stock = self.stock(&row.container_id, row.container_copy)?;
        Some(SpatialPlacement { instance, stock, pose: self.engine_pose(instance.part, &row.pose), hold: if row.pinned { Hold::Pinned } else { Hold::Free } })
    }

    /// ➡️ Every row the problem admits.
    pub fn engine_placements(&self, rows: &[Placement3d]) -> Vec<SpatialPlacement> {
        rows.iter().filter_map(|row| self.engine_placement(row)).collect()
    }

    /// ⬅️ An engine placement as a document row; only a pinned hold is a pin.
    pub fn placement(&self, placement: &SpatialPlacement) -> Option<Placement3d> {
        let key = self.key(placement.instance)?;
        let (container_id, _) = self.containers.get(placement.stock.stock as usize)?;
        let [w, x, y, z] = placement.pose.rotation;
        let [tx, ty, tz] = sub(placement.pose.position, rotate(&matrix(placement.pose.rotation), self.offsets[placement.instance.part as usize])).map(snapped);
        Some(Placement3d { part_id: key.part_id, copy: key.copy, container_id: container_id.clone(), container_copy: placement.stock.copy, pose: Pose3d { x: tx, y: ty, z: tz, qx: snapped(x), qy: snapped(y), qz: snapped(z), qw: snapped(w) }, pinned: placement.hold == Hold::Pinned })
    }

    /// ⬅️ Engine placements as rows in canonical key order.
    pub fn rows(&self, placements: &[SpatialPlacement]) -> BTreeMap<PlacementKey, Placement3d> {
        placements.iter().filter_map(|placement| self.placement(placement)).map(|row| (row.placement_key(), row)).collect()
    }

    /// 🚨️ An engine violation in document terms.
    pub fn violation(&self, found: &Violation) -> Nest3dViolation {
        let stock = found.stock.and_then(|stock| self.containers.get(stock.stock as usize).map(|(id, _)| (id.clone(), stock.copy)));
        Nest3dViolation { kind: found.kind.id().into(), instances: self.keys(&found.instances), container_id: stock.as_ref().map(|(id, _)| id.clone()), container_copy: stock.map(|(_, copy)| copy) }
    }

    /// ⚖️ Every rule the rows break, judged exactly by the engine.
    pub fn verify(&self, rows: &[Placement3d]) -> Vec<Nest3dViolation> {
        semio_s_plugin_nest_spatial::verify(&self.problem, &self.engine_placements(rows)).iter().map(|found| self.violation(found)).collect()
    }

    /// 🧲️ The nearest valid place for a dragged row among the others.
    pub fn snap(&self, rows: &[Placement3d], moved: &Placement3d) -> Option<Placement3d> {
        let mut placement = self.engine_placement(moved)?;
        placement.pose = semio_s_plugin_nest_spatial::nearest_valid(&self.problem, &self.engine_placements(rows), placement)?;
        self.placement(&placement)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
