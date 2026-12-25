//! 📤️ Exports of `s.nest.nest3d`: the placed layout as STL, OBJ and 3MF, the CSV packing list and the JSON or text report.
//! Mesh files put the used container copies side by side along x; the list and the report keep container coordinates.

use super::mesh_formats::{packing_report, CodecError, ContainerUse, Locale, Mesh, PlacedItem, Pose, Report, Unplaced};
use crate::schema::snapshot::{Container3d, ContainerShape3d, Nest3dSnapshot, Part3d, Placement3d, Shape3d};
use std::collections::BTreeSet;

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
    MeshChild { id: String },
    Dangling { part_id: String, copy: u32 },
}

impl ExportError {
    /// 💬️ Localised explanation.
    pub fn message(&self, locale: Locale) -> String {
        match (self, locale) {
            (Self::Codec(error), _) => error.message(locale),
            (Self::MeshChild { id }, Locale::En) => format!("The mesh of \"{id}\" is a linked artifact that is not loaded."),
            (Self::MeshChild { id }, Locale::De) => format!("Das Netz von \"{id}\" ist ein verknüpftes Artefakt, das nicht geladen ist."),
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
        Shape3d::MeshChild { .. } => Err(ExportError::MeshChild { id: part.id.clone() }),
    }
}

/// ⚖️ Enclosed volume and its centroid by signed tetrahedra; a flat mesh has volume zero and its bounds' centre.
pub fn volume_and_centroid(mesh: &Mesh) -> (f64, [f64; 3]) {
    let point = |i: u32| [0, 1, 2].map(|k| mesh.positions[3 * i as usize + k]);
    let (mut six, mut moment) = (0.0, [0.0; 3]);
    for t in mesh.indices.chunks_exact(3) {
        let [a, b, c] = [point(t[0]), point(t[1]), point(t[2])];
        let v = a[0] * (b[1] * c[2] - b[2] * c[1]) + a[1] * (b[2] * c[0] - b[0] * c[2]) + a[2] * (b[0] * c[1] - b[1] * c[0]);
        six += v;
        for k in 0..3 {
            moment[k] += v * (a[k] + b[k] + c[k]) / 4.0;
        }
    }
    let (min, max) = bounds(&mesh.positions);
    if six.abs() < 1e-9 {
        return (0.0, [0, 1, 2].map(|k| (min[k] + max[k]) / 2.0));
    }
    (six.abs() / 6.0, moment.map(|m| m / six))
}

/// 📐️ Axis-aligned bounds of flat xyz positions.
pub fn bounds(positions: &[f64]) -> ([f64; 3], [f64; 3]) {
    positions.chunks_exact(3).fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(min, max), p| ([0, 1, 2].map(|k| min[k].min(p[k])), [0, 1, 2].map(|k| max[k].max(p[k]))))
}

/// 🛢️ Lowest x, highest x and volume of a container.
fn container_extent(container: &Container3d) -> Result<(f64, f64, f64), ExportError> {
    match &container.shape {
        ContainerShape3d::Box { width, depth, height } => Ok((0.0, *width, width * depth * height)),
        ContainerShape3d::Cylinder { radius, height } => Ok((0.0, 2.0 * radius, std::f64::consts::PI * radius * radius * height)),
        ContainerShape3d::Mesh { positions, indices } => {
            let mesh = Mesh { positions: positions.clone(), indices: indices.clone() };
            mesh.validate()?;
            let (min, max) = bounds(&mesh.positions);
            Ok((min[0], max[0], volume_and_centroid(&mesh).0))
        }
        ContainerShape3d::MeshChild { .. } => Err(ExportError::MeshChild { id: container.id.clone() }),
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
    let mut offsets = std::collections::BTreeMap::new();
    let mut cursor = 0.0;
    for (container, copy) in used(document) {
        let (low, high, _) = container_extent(container)?;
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
    placed(document)
        .map(|entry| {
            let (row, part) = entry?;
            let (volume, centroid) = match &part.shape {
                Shape3d::Box { width, depth, height } => (width * depth * height, [width / 2.0, depth / 2.0, height / 2.0]),
                _ => volume_and_centroid(&part_mesh(part)?),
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
    let mut heights = std::collections::BTreeMap::<(&str, u32), f64>::new();
    for (entry, item) in placed(document).zip(&items) {
        let (row, part) = entry?;
        let top = bounds(&part_mesh(part)?.placed(&item.pose)?.positions).1[2];
        let height = heights.entry((row.container_id.as_str(), row.container_copy)).or_insert(0.0);
        *height = height.max(top);
    }
    let containers = used(document)
        .into_iter()
        .map(|(container, copy)| Ok(ContainerUse { container_id: container.id.clone(), copy, volume: container_extent(container)?.2, used_height: heights[&(container.id.as_str(), copy)], max_mass: container.max_mass }))
        .collect::<Result<Vec<_>, ExportError>>()?;
    Ok(packing_report(&items, &containers, &unplaced(document)?)?)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
