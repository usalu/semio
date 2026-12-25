//! 🖼️ The neutral projection the viewer and the editor paint: poses, bounds, container copies side by side, the staging row of unplaced copies, the loading sequence and the figures. Lengths are millimetres.

use crate::io::export;
use crate::problem::{Nest3dProblem, Nest3dViolation};
use crate::schema::snapshot::{Container3d, ContainerShape3d, Nest3dSnapshot, Part3d, Placement3d, PlacementKey, Pose3d, Shape3d, NEST3D_DOCUMENT_SCHEMA};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use std::collections::{BTreeMap, BTreeSet};

#[path = "🎨️paint/🦀️.rs"]
pub mod paint;
#[path = "🧾️tables/🦀️.rs"]
pub mod tables;
#[path = "🔤️words/🦀️.rs"]
pub mod words;

/// 🗣️ The dialect both apps of `s.nest.nest3d` answer to.
pub const NEST_3D_DIALECT: Dialect = Dialect { artifact_kind: NEST3D_DOCUMENT_SCHEMA, standard: StandardId("1"), subset: SubsetId::ANY };

/// ↔️ Millimetres between container copies and in front of the staging row.
pub const GAP: f64 = 200.0;
const COPIES_SHOWN: u32 = 32;
/// 🅿️ Most unplaced copies drawn in the staging row.
pub const STAGE_SHOWN: usize = 200;

/// 📍️ A point or extent in millimetres.
pub type V3 = [f64; 3];

/// 🔄️ Turns `v` by the unit quaternion `[x, y, z, w]`.
pub fn rotate(q: [f64; 4], v: V3) -> V3 {
    let cross = |a: V3, b: V3| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let axis = [q[0], q[1], q[2]];
    let first = cross(axis, v).map(|c| 2.0 * c);
    let second = cross(axis, first);
    [0, 1, 2].map(|i| v[i] + q[3] * first[i] + second[i])
}

/// ✖️ The quaternion turning by `b` and then by `a`.
pub fn multiply(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    let [ax, ay, az, aw] = a;
    let [bx, by, bz, bw] = b;
    let out = [aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx, aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz];
    let norm = out.iter().map(|c| c * c).sum::<f64>().sqrt();
    out.map(|c| c / norm)
}

/// 🧭️ The unit quaternion of `angle` radians about `axis`; `None` for no axis.
pub fn axis_angle(axis: V3, angle: f64) -> Option<[f64; 4]> {
    let length = axis.iter().map(|c| c * c).sum::<f64>().sqrt();
    (length > 1e-9 && angle.is_finite()).then(|| {
        let s = (angle / 2.0).sin() / length;
        [axis[0] * s, axis[1] * s, axis[2] * s, (angle / 2.0).cos()]
    })
}

/// 🔑️ The selection id of one copy, `partId#copy`.
pub fn key_id(key: &PlacementKey) -> String {
    format!("{}#{}", key.part_id, key.copy)
}

/// 🔑️ Parses a `partId#copy` selection id.
pub fn parse_key(id: &str) -> Option<PlacementKey> {
    let (part, copy) = id.rsplit_once('#')?;
    Some(PlacementKey { part_id: part.to_string(), copy: copy.parse().ok()? })
}

/// 🕸️ The triangles of a part in its local frame; a mesh child nobody loaded stands as a box of 100 mm.
pub fn part_mesh(part: &Part3d) -> (Vec<f64>, Vec<u32>) {
    let mesh = export::part_mesh(part).or_else(|_| export::part_mesh(&Part3d { shape: Shape3d::default(), ..part.clone() }));
    mesh.map_or_else(|_| Default::default(), |mesh| (mesh.positions, mesh.indices))
}

/// 📐️ The bounds of a part in its local frame.
pub fn part_bounds(part: &Part3d) -> (V3, V3) {
    match &part.shape {
        Shape3d::Box { width, depth, height } => ([0.0; 3], [*width, *depth, *height]),
        _ => export::bounds(&part_mesh(part).0),
    }
}

/// 📐️ The bounds of a container in its own frame.
pub fn container_bounds(container: &Container3d) -> (V3, V3) {
    match &container.shape {
        ContainerShape3d::Box { width, depth, height } => ([0.0; 3], [*width, *depth, *height]),
        ContainerShape3d::Cylinder { radius, height } => ([0.0; 3], [2.0 * radius, 2.0 * radius, *height]),
        ContainerShape3d::Mesh { positions, .. } => export::bounds(positions),
        ContainerShape3d::MeshChild { .. } => ([0.0; 3], [1000.0; 3]),
    }
}

/// 📦️ The bounds of a box `(min, max)` turned and moved by `pose`, then shifted by `offset`.
pub fn posed_bounds(local: (V3, V3), pose: &Pose3d, offset: V3) -> (V3, V3) {
    let q = [pose.qx, pose.qy, pose.qz, pose.qw];
    let at = [pose.x + offset[0], pose.y + offset[1], pose.z + offset[2]];
    (0..8).fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(min, max), corner| {
        let turned = rotate(q, [0, 1, 2].map(|i| if corner >> i & 1 == 1 { local.1[i] } else { local.0[i] }));
        let p: V3 = [0, 1, 2].map(|i| turned[i] + at[i]);
        ([0, 1, 2].map(|i| min[i].min(p[i])), [0, 1, 2].map(|i| max[i].max(p[i])))
    })
}

/// 🗳️ One container copy and where the layout puts it.
#[derive(Clone, Debug, PartialEq)]
pub struct Bin {
    pub container_id: String,
    pub copy: u32,
    pub offset: V3,
    pub min: V3,
    pub max: V3,
}

/// 🗳️ The used copies of every container and the next empty one, side by side along x.
pub fn bins(document: &Nest3dSnapshot) -> Vec<Bin> {
    let mut cursor = 0.0;
    let mut out = Vec::new();
    for container in &document.containers {
        let used = document.placements.iter().filter(|row| row.container_id == container.id).map(|row| row.container_copy + 1).max().unwrap_or(0);
        let (min, max) = container_bounds(container);
        for copy in 0..(used + 1).min(container.quantity).min(COPIES_SHOWN.max(used)) {
            let offset = [cursor - min[0], 0.0, 0.0];
            out.push(Bin { container_id: container.id.clone(), copy, offset, min: [cursor, min[1], min[2]], max: [cursor + max[0] - min[0], max[1], max[2]] });
            cursor += max[0] - min[0] + GAP;
        }
    }
    out
}

/// 🔎️ The container copy a placement lies in.
pub fn bin_of<'a>(bins: &'a [Bin], row: &Placement3d) -> Option<&'a Bin> {
    bins.iter().find(|bin| bin.container_id == row.container_id && bin.copy == row.container_copy)
}

/// 🎯️ The container copy whose floor plan holds the point.
pub fn bin_at(bins: &[Bin], point: V3) -> Option<&Bin> {
    bins.iter().find(|bin| (0..2).all(|i| point[i] >= bin.min[i] && point[i] <= bin.max[i]))
}

/// 🕳️ Every part copy without a placement, in document order, at most `limit`.
pub fn unplaced(document: &Nest3dSnapshot, limit: usize) -> Vec<PlacementKey> {
    let taken: BTreeSet<(&str, u32)> = document.placements.iter().map(|row| (row.part_id.as_str(), row.copy)).collect();
    document.parts.iter().flat_map(|part| (0..part.quantity).filter(|copy| !taken.contains(&(part.id.as_str(), *copy))).map(|copy| PlacementKey { part_id: part.id.clone(), copy })).take(limit).collect()
}

/// 🧱️ One drawn copy: its row (container-local, or world for a staged one), its world bounds and its container copy.
#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    pub id: String,
    pub part: usize,
    pub row: Placement3d,
    pub staged: bool,
    pub offset: V3,
    pub min: V3,
    pub max: V3,
}

impl Body {
    /// 🎯️ The middle of the world bounds.
    pub fn centre(&self) -> V3 {
        [0, 1, 2].map(|i| (self.min[i] + self.max[i]) / 2.0)
    }
}

/// 🧱️ The bodies of `rows`, then of the unplaced copies waiting in a row in front of the containers.
pub fn bodies(document: &Nest3dSnapshot, rows: &[Placement3d]) -> Vec<Body> {
    let bins = bins(document);
    let parts: BTreeMap<&str, (usize, (V3, V3))> = document.parts.iter().enumerate().map(|(index, part)| (part.id.as_str(), (index, part_bounds(part)))).collect();
    let mut out: Vec<Body> = rows
        .iter()
        .filter_map(|row| {
            let (part, local) = parts.get(row.part_id.as_str())?;
            let offset = bin_of(&bins, row)?.offset;
            let (min, max) = posed_bounds(*local, &row.pose, offset);
            Some(Body { id: key_id(&row.placement_key()), part: *part, row: row.clone(), staged: false, offset, min, max })
        })
        .collect();
    let drawn: BTreeSet<String> = out.iter().map(|body| body.id.clone()).collect();
    let width = bins.iter().map(|bin| bin.max[0]).fold(1000.0, f64::max);
    let (mut x, mut y, mut deepest) = (0.0_f64, -GAP, 0.0_f64);
    let waiting = unplaced(document, STAGE_SHOWN + rows.len()).into_iter().filter(|key| !drawn.contains(&key_id(key))).take(STAGE_SHOWN);
    for key in waiting {
        let Some((part, local)) = parts.get(key.part_id.as_str()) else { continue };
        let size: V3 = [0, 1, 2].map(|i| local.1[i] - local.0[i]);
        if x > 0.0 && x + size[0] > width {
            (x, y, deepest) = (0.0, y - deepest - GAP / 2.0, 0.0);
        }
        deepest = deepest.max(size[1]);
        let pose = Pose3d { x: x - local.0[0], y: y - local.1[1], z: -local.0[2], ..Pose3d::default() };
        let (min, max) = posed_bounds(*local, &pose, [0.0; 3]);
        out.push(Body { id: key_id(&key), part: *part, row: Placement3d { part_id: key.part_id, copy: key.copy, pose, ..Placement3d::default() }, staged: true, offset: [0.0; 3], min, max });
        x += size[0] + GAP / 2.0;
    }
    out
}

/// ⚖️ Every rule the layout breaks, judged exactly by the engine; a document without an engine problem yields none.
pub fn violations(document: &Nest3dSnapshot) -> Vec<Nest3dViolation> {
    Nest3dProblem::new(document).map(|problem| problem.verify(&document.placements)).unwrap_or_default()
}

/// 🚨️ The ids of the copies named by a broken rule.
pub fn violating(violations: &[Nest3dViolation]) -> BTreeSet<String> {
    violations.iter().flat_map(|violation| violation.instances.iter().map(key_id)).collect()
}

/// 🚚️ The order the placed copies are loaded in: the engine's order, then the rest from the floor up.
pub fn sequence(document: &Nest3dSnapshot) -> Vec<PlacementKey> {
    let mut out: Vec<PlacementKey> = Nest3dProblem::new(document)
        .ok()
        .and_then(|problem| {
            let report = semio_s_plugin_nest_spatial::report(problem.problem(), &problem.engine_placements(&document.placements)).ok()?;
            Some(report.sequence.iter().filter_map(|instance| problem.key(*instance)).collect())
        })
        .unwrap_or_default();
    let listed: BTreeSet<PlacementKey> = out.iter().cloned().collect();
    let mut rest: Vec<&Placement3d> = document.placements.iter().filter(|row| !listed.contains(&row.placement_key())).collect();
    rest.sort_by(|a, b| (&a.container_id, a.container_copy).cmp(&(&b.container_id, b.container_copy)).then(a.pose.z.total_cmp(&b.pose.z)).then(a.pose.y.total_cmp(&b.pose.y)).then(a.pose.x.total_cmp(&b.pose.x)));
    out.extend(rest.into_iter().map(Placement3d::placement_key));
    out
}

/// 📊️ The figures of one used container copy.
#[derive(Clone, Debug, PartialEq)]
pub struct Cargo {
    pub container_id: String,
    pub copy: u32,
    pub items: usize,
    pub mass: f64,
    pub height: f64,
    pub fill: f64,
    pub centre_of_mass: Option<V3>,
    pub overweight: bool,
}

/// 📊️ The figures of the layout.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Figures {
    pub placed: usize,
    pub unplaced: u64,
    pub mass: f64,
    pub cargo: Vec<Cargo>,
}

/// 📊️ Counts and, per used container copy, the figures of the packing report.
pub fn figures(document: &Nest3dSnapshot) -> Figures {
    let total: u64 = document.parts.iter().map(|part| u64::from(part.quantity)).sum();
    let placed = document.placements.len();
    let mut out = Figures { placed, unplaced: total.saturating_sub(placed as u64), mass: 0.0, cargo: Vec::new() };
    if let Ok(report) = export::report(document) {
        out.cargo = report.containers.iter().map(|c| Cargo { container_id: c.container_id.clone(), copy: c.copy, items: c.items, mass: c.mass, height: c.used_height, fill: c.fill_ratio, centre_of_mass: c.centre_of_mass, overweight: c.overweight }).collect();
        out.mass = out.cargo.iter().map(|cargo| cargo.mass).sum();
    }
    out
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
