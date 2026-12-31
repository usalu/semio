//! 📤️ Exports of `s.nest.nest3d`: the placed layout as STL, OBJ and 3MF, the CSV packing list and the JSON or text report.
//! Mesh files put the used container copies side by side along x; the list and the report keep container coordinates.

use super::mesh_formats::{packing_report, CodecError, ContainerUse, Locale, Mesh, PlacedItem, Pose, Report, Unplaced};
use crate::schema::snapshot::{mesh_bounds, resolve_mesh_child, scaled_mesh_positions, Container3d, ContainerShape3d, MeshChildGeometryError, Nest3dSnapshot, Objective3d, Part3d, Placement3d, Shape3d};
use std::collections::{btree_map::Entry, BTreeMap, BTreeSet};

#[path = "🧵️serializers/🗿️artifacts/🔺️stl/🔖️ascii/✳️any/🦀️.rs"]
pub mod stl;
#[path = "🧵️serializers/🗿️artifacts/🗽️obj/🔖️3.0/✳️any/🦀️.rs"]
pub mod obj;
#[path = "🧵️serializers/🗿️artifacts/🖨️3mf/🔖️1.0/✳️any/🦀️.rs"]
pub mod threemf;
#[path = "🧵️serializers/🗿️artifacts/📊️csv/🔖️rfc4180/✳️any/🦀️.rs"]
pub mod csv;
#[path = "🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs"]
pub mod json;
#[path = "🧵️serializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🦀️.rs"]
pub mod txt;

/// ↔️ Millimetres between two container copies in a mesh export.
pub const CONTAINER_GAP: f64 = 100.0;

/// 🧮️ Most part copies one report lists.
pub const COPY_LIMIT: u64 = 1_000_000;

/// 🚨️ Why a document has no export.
#[derive(Clone, Debug, PartialEq)]
pub enum ExportError {
    Codec(CodecError),
    MeshChild { id: String, reason: MeshChildGeometryError },
    InvalidMesh { id: String },
    Dangling { part_id: String, copy: u32 },
}

impl ExportError {
    /// 💬️ Localised explanation.
    pub fn message(&self, locale: Locale) -> String {
        match (self, locale) {
            (Self::Codec(error), _) => error.message(locale),
            (Self::MeshChild { id, reason }, Locale::En) => format!("The mesh of \"{id}\" cannot be resolved: {reason:?}."),
            (Self::MeshChild { id, reason }, Locale::De) => format!("Das Netz von \"{id}\" kann nicht aufgelöst werden: {reason:?}."),
            (Self::InvalidMesh { id }, Locale::En) => format!("The mesh of \"{id}\" has an invalid scale."),
            (Self::InvalidMesh { id }, Locale::De) => format!("Das Netz von \"{id}\" hat eine ungültige Skalierung."),
            (Self::Dangling { part_id, copy }, Locale::En) => format!("Placement {part_id}#{copy} names a missing part or container copy."),
            (Self::Dangling { part_id, copy }, Locale::De) => format!("Platzierung {part_id}#{copy} verweist auf ein fehlendes Teil oder einen fehlenden Behälter."),
        }
    }
}

impl std::fmt::Display for ExportError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message(Locale::En))
    }
}

impl std::error::Error for ExportError {}

impl From<CodecError> for ExportError {
    fn from(error: CodecError) -> Self {
        Self::Codec(error)
    }
}

/// 🧱️ A box with its min corner at the origin, wound outward.
fn box_mesh(width: f64, depth: f64, height: f64) -> Mesh {
    let positions = (0..8).flat_map(|i| [if matches!(i % 4, 1 | 2) { width } else { 0.0 }, if i % 4 >= 2 { depth } else { 0.0 }, if i >= 4 { height } else { 0.0 }]).collect();
    let indices = vec![0, 2, 1, 0, 3, 2, 4, 5, 6, 4, 6, 7, 0, 1, 5, 0, 5, 4, 1, 2, 6, 1, 6, 5, 2, 3, 7, 2, 7, 6, 3, 0, 4, 3, 4, 7];
    Mesh { positions, indices }
}

/// 🕸️ The mesh of a part in its local frame.
pub fn part_mesh(part: &Part3d) -> Result<Mesh, ExportError> {
    match &part.shape {
        Shape3d::Box { width, depth, height } => Ok(box_mesh(*width, *depth, *height)),
        Shape3d::Mesh { positions, indices } => {
            let mesh = Mesh { positions: positions.clone(), indices: indices.clone() };
            mesh.validate()?;
            Ok(mesh)
        }
        Shape3d::MeshChild { child } => {
            let (positions, indices) = resolve_mesh_child(child).map_err(|reason| ExportError::MeshChild { id: part.id.clone(), reason })?;
            Ok(Mesh { positions: positions.into_iter().flatten().collect(), indices: indices.into_iter().flatten().collect() })
        },
    }
}

/// ⚖️ Enclosed volume and its centroid by signed tetrahedra; a flat mesh has volume zero and its bounds' centre.
pub fn volume_and_centroid(mesh: &Mesh) -> (f64, [f64; 3]) {
    let point = |index: u32| [0, 1, 2].map(|axis| mesh.positions[3 * index as usize + axis]);
    let (min, max) = bounds(&mesh.positions);
    let centre = [0, 1, 2].map(|axis| min[axis] / 2.0 + max[axis] / 2.0);
    let Some(&first) = mesh.indices.first() else { return (0.0, centre) };
    let origin = point(first);
    let local = |index| {
        let p = point(index);
        [0, 1, 2].map(|axis| p[axis] - origin[axis])
    };
    let (mut six, mut moment) = (0.0, [0.0; 3]);
    for t in mesh.indices.chunks_exact(3) {
        let [a, b, c] = [local(t[0]), local(t[1]), local(t[2])];
        let volume = a[0] * (b[1] * c[2] - b[2] * c[1]) + a[1] * (b[2] * c[0] - b[0] * c[2]) + a[2] * (b[0] * c[1] - b[1] * c[0]);
        six += volume;
        for axis in 0..3 {
            moment[axis] += volume * (a[axis] / 4.0 + b[axis] / 4.0 + c[axis] / 4.0);
        }
    }
    if six == 0.0 || !six.is_finite() {
        return (0.0, centre);
    }
    let centroid = [0, 1, 2].map(|axis| origin[axis] + moment[axis] / six);
    (six.abs() / 6.0, if centroid.iter().all(|coordinate| coordinate.is_finite()) { centroid } else { centre })
}

/// 📐️ Axis-aligned bounds of flat xyz positions.
pub fn bounds(positions: &[f64]) -> ([f64; 3], [f64; 3]) {
    positions.chunks_exact(3).fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(min, max), p| ([0, 1, 2].map(|k| min[k].min(p[k])), [0, 1, 2].map(|k| max[k].max(p[k]))))
}

/// 📐️ Bounds of an inline mesh scaled about its authored minimum without copying vertices.
pub fn scaled_mesh_bounds(positions: &[f64], scale: [f64; 3]) -> Option<([f64; 3], [f64; 3])> {
    let (min, max) = mesh_bounds(positions)?;
    let mut scaled_max = max;
    for axis in 0..3 {
        let factor = scale[axis];
        if !factor.is_finite() || factor <= 0.0 || max[axis] <= min[axis] { return None; }
        if factor != 1.0 {
            let extent = max[axis] - min[axis];
            let end = min[axis] + extent * factor;
            if !extent.is_finite() || !end.is_finite() || end <= min[axis] { return None; }
            scaled_max[axis] = end;
        }
    }
    Some((min, scaled_max))
}

/// 🛢️ Lowest x, highest x and volume of a container.
fn container_extent(container: &Container3d) -> Result<(f64, f64, f64), ExportError> {
    match &container.shape {
        ContainerShape3d::Box { width, depth, height } => Ok((0.0, *width, width * depth * height)),
        ContainerShape3d::Cylinder { radius, height } => Ok((0.0, 2.0 * radius, std::f64::consts::PI * radius * radius * height)),
        ContainerShape3d::Mesh { positions, indices, scale, .. } => {
            let (min, max) = scaled_mesh_bounds(positions, *scale).ok_or_else(|| ExportError::InvalidMesh { id: container.id.clone() })?;
            let positions = scaled_mesh_positions(positions, *scale).ok_or_else(|| ExportError::InvalidMesh { id: container.id.clone() })?;
            let mesh = Mesh { positions, indices: indices.clone() };
            mesh.validate()?;
            Ok((min[0], max[0], volume_and_centroid(&mesh).0))
        }
        ContainerShape3d::MeshChild { child, scale } => {
            let (vertices, triangles) = resolve_mesh_child(child).map_err(|reason| ExportError::MeshChild { id: container.id.clone(), reason })?;
            let positions: Vec<_> = vertices.into_iter().flatten().collect();
            let positions = scaled_mesh_positions(&positions, *scale).ok_or_else(|| ExportError::InvalidMesh { id: container.id.clone() })?;
            let mesh = Mesh { positions, indices: triangles.into_iter().flatten().collect() };
            let (min, max) = bounds(&mesh.positions);
            Ok((min[0], max[0], volume_and_centroid(&mesh).0))
        },
    }
}

fn pose(row: &Placement3d) -> Pose {
    let p = row.pose;
    Pose { x: p.x, y: p.y, z: p.z, qx: p.qx, qy: p.qy, qz: p.qz, qw: p.qw }
}

/// 📇️ The part of every placement, refusing dangling rows.
fn placed(document: &Nest3dSnapshot) -> impl Iterator<Item = Result<(&Placement3d, &Part3d), ExportError>> {
    document.placements.iter().map(|row| match document.part(&row.part_id) {
        Some(part) if document.admits(row) => Ok((row, part)),
        _ => Err(ExportError::Dangling { part_id: row.part_id.clone(), copy: row.copy }),
    })
}

/// 🗃️ The used container copies in document order.
fn used(document: &Nest3dSnapshot) -> Vec<(&Container3d, u32)> {
    let copies: BTreeSet<(&str, u32)> = document.placements.iter().map(|row| (row.container_id.as_str(), row.container_copy)).collect();
    copies.into_iter().filter_map(|(id, copy)| document.container(id).map(|container| (container, copy))).collect()
}

/// 🧊️ One placed copy as it appears in a mesh export.
pub struct Arranged<'a> {
    pub name: String,
    pub part_id: &'a str,
    pub mesh: Mesh,
    pub pose: Pose,
}

/// 🚚️ Every placed copy with its local mesh and its pose in the side-by-side scene.
pub fn arranged(document: &Nest3dSnapshot) -> Result<Vec<Arranged<'_>>, ExportError> {
    let mut offsets = BTreeMap::new();
    let mut extents = BTreeMap::new();
    let mut cursor = 0.0;
    for (container, copy) in used(document) {
        let (low, high, _) = match extents.entry(container.id.as_str()) {
            Entry::Occupied(entry) => *entry.get(),
            Entry::Vacant(entry) => *entry.insert(container_extent(container)?),
        };
        offsets.insert((container.id.as_str(), copy), cursor - low);
        cursor += high - low + CONTAINER_GAP;
    }
    placed(document)
        .map(|entry| {
            let (row, part) = entry?;
            let mut moved = pose(row);
            moved.x += offsets[&(row.container_id.as_str(), row.container_copy)];
            Ok(Arranged { name: format!("{}:{}@{}:{}", row.part_id, row.copy, row.container_id, row.container_copy), part_id: &part.id, mesh: part_mesh(part)?, pose: moved })
        })
        .collect()
}

/// 📦️ The packing list rows in placement order, in container coordinates.
pub fn placed_items(document: &Nest3dSnapshot) -> Result<Vec<PlacedItem>, ExportError> {
    let mut geometry = BTreeMap::new();
    placed(document)
        .map(|entry| {
            let (row, part) = entry?;
            let (volume, centroid) = match geometry.entry(part.id.as_str()) {
                Entry::Occupied(entry) => *entry.get(),
                Entry::Vacant(entry) => *entry.insert(match &part.shape {
                    Shape3d::Box { width, depth, height } => (width * depth * height, [width / 2.0, depth / 2.0, height / 2.0]),
                    _ => volume_and_centroid(&part_mesh(part)?),
                }),
            };
            let centre_of_mass = part.centre_of_mass.as_deref().and_then(|c| <[f64; 3]>::try_from(c).ok()).unwrap_or(centroid);
            Ok(PlacedItem { part_id: row.part_id.clone(), copy: row.copy, label: part.label.clone(), container_id: row.container_id.clone(), container_copy: row.container_copy, pose: pose(row), mass: part.mass, volume, centre_of_mass, pinned: row.pinned })
        })
        .collect()
}

/// 🕳️ Every part copy without a placement.
pub fn unplaced(document: &Nest3dSnapshot) -> Result<Vec<Unplaced>, ExportError> {
    if document.parts.iter().map(|part| u64::from(part.quantity)).sum::<u64>() > COPY_LIMIT {
        return Err(CodecError::TooLarge.into());
    }
    let taken: BTreeSet<(&str, u32)> = document.placements.iter().map(|row| (row.part_id.as_str(), row.copy)).collect();
    Ok(document.parts.iter().flat_map(|part| (0..part.quantity).filter(|copy| !taken.contains(&(part.id.as_str(), *copy))).map(|copy| Unplaced { part_id: part.id.clone(), copy })).collect())
}

/// 📋️ Fill, mass, balance and height per used container copy.
pub fn report(document: &Nest3dSnapshot) -> Result<Report, ExportError> {
    let items = placed_items(document)?;
    let mut heights = BTreeMap::<(&str, u32), f64>::new();
    for (entry, item) in placed(document).zip(&items) {
        let (row, part) = entry?;
        let top = bounds(&part_mesh(part)?.placed(&item.pose)?.positions).1[2];
        let height = heights.entry((row.container_id.as_str(), row.container_copy)).or_insert(0.0);
        *height = height.max(top);
    }
    let mut volumes = BTreeMap::new();
    let containers = used(document)
        .into_iter()
        .map(|(container, copy)| {
            let volume = match volumes.entry(container.id.as_str()) {
                Entry::Occupied(entry) => *entry.get(),
                Entry::Vacant(entry) => *entry.insert(container_extent(container)?.2),
            };
            Ok(ContainerUse { container_id: container.id.clone(), copy, volume, used_height: heights[&(container.id.as_str(), copy)], max_mass: container.max_mass })
        })
        .collect::<Result<Vec<_>, ExportError>>()?;
    let mut report = packing_report(&items, &containers, &unplaced(document)?)?;
    if let Some(target) = document.rules.target_volume.filter(|_| document.rules.objective == Objective3d::SubsetSum) {
        if let Ok(problem) = crate::problem::Nest3dProblem::new(document) {
            if problem.verify(&document.placements).is_empty() {
                if let Ok(spatial) = semio_s_plugin_nest_spatial::report(problem.problem(), &problem.engine_placements(&document.placements)) {
                    report.subset_volume = Some(super::mesh_formats::SubsetVolume { packed: spatial.packed_volume, target });
                }
            }
        }
    }
    Ok(report)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
