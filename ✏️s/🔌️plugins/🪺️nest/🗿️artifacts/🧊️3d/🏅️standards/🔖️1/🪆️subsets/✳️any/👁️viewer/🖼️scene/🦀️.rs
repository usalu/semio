//! 🖼️ The neutral projection the viewer and the editor paint: poses, bounds, container copies side by side, the staging row of unplaced copies, the loading sequence and the figures. Lengths are millimetres.

use crate::io::export;
use crate::problem::{LinkedMeshSlot, Nest3dProblem, Nest3dViolation};
use crate::schema::snapshot::{resolve_mesh_child, Container3d, ContainerShape3d, Nest3dSnapshot, Objective3d, Part3d, Placement3d, PlacementKey, Pose3d, Shape3d, NEST3D_DOCUMENT_SCHEMA};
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
/// 🅿️ Most unplaced copies drawn in the staging row.
pub const STAGE_SHOWN: usize = 200;

/// 📍️ A point or extent in millimetres.
pub type V3 = [f64; 3];

/// 🪆️ Converted geometry captured from a viewer's immutable child view.
#[derive(Default)]
pub struct ViewerChildMeshes {
    pub parts: BTreeMap<String, ViewerChildMesh>,
    pub containers: BTreeMap<String, ViewerChildMesh>,
}

/// 📎️ Whether the document has geometry owned by a composed mesh child.
pub fn has_linked_meshes(document: &Nest3dSnapshot) -> bool {
    document.parts.iter().any(|part| matches!(&part.shape, Shape3d::MeshChild { .. }))
        || document.containers.iter().any(|container| matches!(&container.shape, ContainerShape3d::MeshChild { .. }))
}

pub use crate::problem::children::ViewerChildMesh;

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

/// 🔑️ The interactive selection id of one copy.
pub fn key_id(key: &PlacementKey) -> String {
    format!("copy:{}#{}", key.part_id, key.copy)
}

/// 🏷️ The unchanged human-readable copy label.
pub fn copy_label(key: &PlacementKey) -> String { format!("{}#{}", key.part_id, key.copy) }

/// 🔑️ Parses a canonical copy selection id, preserving the raw part id.
pub fn parse_key(id: &str) -> Option<PlacementKey> {
    let (part, copy) = id.strip_prefix("copy:")?.rsplit_once('#')?;
    if part.is_empty() || copy.is_empty() || !copy.bytes().all(|c| c.is_ascii_digit()) || (copy.len() > 1 && copy.starts_with('0')) { return None; }
    Some(PlacementKey { part_id: part.to_string(), copy: copy.parse().ok()? })
}

/// 🎯️ The exact target copy in the shared selection domain.
pub fn target_copy_id(container: &str, copy: u32) -> String { format!("target-copy:{container}#{copy}") }

/// 🔎️ Parses an exact target copy without restricting the target identifier.
pub fn parse_target_copy(id: &str) -> Option<(&str, u32)> {
    let (container, copy) = id.strip_prefix("target-copy:")?.rsplit_once('#')?;
    if container.is_empty() || copy.is_empty() || !copy.bytes().all(|byte| byte.is_ascii_digit()) || (copy.len() > 1 && copy.starts_with('0')) { return None; }
    Some((container, copy.parse().ok()?))
}

/// 🧱️ Stable obstacle identity without restricting either ID's characters.
pub fn obstacle_key(container: &str, obstacle: &str) -> String {
    format!("obstacle:{}:{}{}", container.len(), container, obstacle)
}

/// 🔎️ Separates a target and obstacle identity.
pub fn parse_obstacle_key(id: &str) -> Option<(&str, &str)> {
    let (length, rest) = id.strip_prefix("obstacle:")?.split_once(':')?;
    if length.starts_with('0') || !length.bytes().all(|byte| byte.is_ascii_digit()) { return None; }
    let (container, obstacle) = rest.split_at_checked(length.parse().ok()?)?;
    (!obstacle.is_empty()).then_some((container, obstacle))
}

/// 🎯️ The granularity of one selection id.
pub fn selection_granularity(id: &str) -> &'static str {
    if id.starts_with("obstacle:") {
        "obstacle"
    } else if id.starts_with("part:") {
        "part"
    } else if id.starts_with("target-copy:") {
        "target-copy"
    } else if id.starts_with("container:") {
        "container"
    } else {
        "instance"
    }
}

/// 🕸️ The triangles of a part in its local frame; unresolved children have no triangles.
pub fn part_mesh(part: &Part3d) -> (Vec<f64>, Vec<u32>) {
    let mesh = export::part_mesh(part);
    mesh.map_or_else(|_| Default::default(), |mesh| (mesh.positions, mesh.indices))
}

/// 📐️ The bounds of a part in its local frame.
pub fn part_bounds(part: &Part3d) -> (V3, V3) {
    match &part.shape {
        Shape3d::Box { width, depth, height } => ([0.0; 3], [*width, *depth, *height]),
        Shape3d::Mesh { positions, indices } if !positions.is_empty() && crate::io::mesh_formats::Mesh::validate_buffers(positions, indices).is_ok() => export::bounds(positions),
        Shape3d::Mesh { .. } => ([0.0; 3], [0.0; 3]),
        _ => { let positions = part_mesh(part).0; if positions.is_empty() { ([0.0; 3], [0.0; 3]) } else { export::bounds(&positions) } },
    }
}

/// 📐️ The bounds of a container in its own frame.
pub fn container_bounds(container: &Container3d) -> (V3, V3) {
    container_bounds_for(container, None).unwrap_or(([0.0; 3], [0.0; 3]))
}

fn container_bounds_for(container: &Container3d, children: Option<&ViewerChildMeshes>) -> Option<(V3, V3)> {
    match &container.shape {
        ContainerShape3d::Box { width, depth, height } => Some(([0.0; 3], [*width, *depth, *height])),
        ContainerShape3d::Cylinder { radius, height } => Some(([0.0; 3], [2.0 * radius, 2.0 * radius, *height])),
        ContainerShape3d::Mesh { positions, scale, .. } => export::scaled_mesh_bounds(positions, *scale),
        ContainerShape3d::MeshChild { child, scale } => match children {
            Some(children) => export::scaled_mesh_bounds(&children.containers.get(&container.id)?.positions, *scale),
            None => {
                let (vertices, _) = resolve_mesh_child(child).ok()?;
                export::scaled_mesh_bounds(&vertices.into_iter().flatten().collect::<Vec<_>>(), *scale)
            }
        },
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
    bins_for(document, &document.placements)
}

/// 🗺️ Container copies in the placement projection shared by paint and gestures.
pub fn bins_for(document: &Nest3dSnapshot, rows: &[Placement3d]) -> Vec<Bin> {
    bins_for_with(document, rows, None)
}

/// 🪆️ Target copies using the exact captured linked geometry when available.
pub fn bins_for_with(document: &Nest3dSnapshot, rows: &[Placement3d], children: Option<&ViewerChildMeshes>) -> Vec<Bin> {
    let mut used_copies = BTreeMap::<&str, BTreeSet<u32>>::new();
    for row in rows {
        used_copies.entry(&row.container_id).or_default().insert(row.container_copy);
    }
    let mut cursor = 0.0;
    let mut out = Vec::new();
    for container in &document.containers {
        let mut used = used_copies.remove(container.id.as_str()).unwrap_or_default();
        used.retain(|copy| *copy < container.quantity);
        if let Some(empty) = (0..container.quantity).find(|copy| !used.contains(copy)) {
            used.insert(empty);
        }
        if used.is_empty() { continue; }
        let Some((min, max)) = container_bounds_for(container, children) else { continue };
        for copy in used {
            let offset = [cursor - min[0], 0.0, 0.0];
            out.push(Bin { container_id: container.id.clone(), copy, offset, min: [cursor, min[1], min[2]], max: [cursor + max[0] - min[0], max[1], max[2]] });
            cursor += max[0] - min[0] + GAP;
        }
    }
    out
}

/// 🧭️ Adds at most one requested target copy without moving the base layout or waiting row.
pub fn bins_for_reveal(document: &Nest3dSnapshot, rows: &[Placement3d], children: Option<&ViewerChildMeshes>, reveal: Option<&str>) -> Vec<Bin> {
    let mut bins = bins_for_with(document, rows, children);
    let Some((id, copy)) = reveal.and_then(parse_target_copy) else { return bins };
    if document.container(id).is_none_or(|container| copy >= container.quantity) || bins.iter().any(|bin| bin.container_id == id && bin.copy == copy) { return bins; }
    let Some(mut extra) = bins.iter().find(|bin| bin.container_id == id).cloned() else { return bins };
    let top = bins.iter().map(|bin| bin.max[1]).fold(0.0, f64::max) + GAP;
    let shift = top - extra.min[1];
    extra.copy = copy;
    extra.offset[1] += shift;
    extra.min[1] += shift;
    extra.max[1] += shift;
    bins.push(extra);
    bins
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
    unplaced_for(document, &document.placements, limit)
}

/// 🕳️ The waiting copies against the displayed placements.
pub fn unplaced_for(document: &Nest3dSnapshot, rows: &[Placement3d], limit: usize) -> Vec<PlacementKey> {
    let taken: BTreeSet<(&str, u32)> = rows.iter().map(|row| (row.part_id.as_str(), row.copy)).collect();
    unplaced_with_taken(document, &taken, limit)
}

fn waiting_count(document: &Nest3dSnapshot, taken: &BTreeSet<(&str, u32)>) -> u64 {
    let mut remaining = semio_s_plugin_nest_spatial::problem::INSTANCE_LIMIT;
    document.parts.iter().map(|part| {
        let quantity = u64::from(part.quantity).min(remaining) as u32;
        remaining -= u64::from(quantity);
        let placed = taken.range((part.id.as_str(), 0)..(part.id.as_str(), quantity)).count() as u64;
        u64::from(quantity) - placed
    }).sum()
}

/// 📄️ The number of staging pages, including one empty page when nothing waits.
pub fn waiting_page_count(document: &Nest3dSnapshot, rows: &[Placement3d]) -> u32 {
    let taken: BTreeSet<(&str, u32)> = rows.iter().map(|row| (row.part_id.as_str(), row.copy)).collect();
    page_count(waiting_count(document, &taken))
}

fn page_count(count: u64) -> u32 {
    count.div_ceil(STAGE_SHOWN as u64).max(1).min(u64::from(u32::MAX)) as u32
}

fn unplaced_with_taken(document: &Nest3dSnapshot, taken: &BTreeSet<(&str, u32)>, limit: usize) -> Vec<PlacementKey> {
    waiting_slice(document, taken, 0, limit, u64::MAX)
}

fn waiting_slice(document: &Nest3dSnapshot, taken: &BTreeSet<(&str, u32)>, mut skip: u64, limit: usize, mut remaining: u64) -> Vec<PlacementKey> {
    let mut out = Vec::new();
    for part in &document.parts {
        let quantity = u64::from(part.quantity).min(remaining) as u32;
        remaining -= u64::from(quantity);
        let mut start = 0;
        for end in taken.range((part.id.as_str(), 0)..(part.id.as_str(), quantity)).map(|(_, copy)| *copy).chain(std::iter::once(quantity)) {
            let gap = u64::from(end - start);
            let first = start + skip.min(gap) as u32;
            skip = skip.saturating_sub(gap);
            for copy in first..end {
                if out.len() == limit { return out; }
                out.push(PlacementKey { part_id: part.id.clone(), copy });
            }
            start = end.saturating_add(1);
        }
    }
    out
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
        [0, 1, 2].map(|i| self.min[i] / 2.0 + self.max[i] / 2.0)
    }
}

/// 🧱️ The bodies of `rows`, then of the unplaced copies waiting in a row in front of the containers.
pub fn bodies(document: &Nest3dSnapshot, rows: &[Placement3d]) -> Vec<Body> {
    bodies_in(document, rows, &bins_for(document, rows), &[], 0)
}

/// 🎯️ The visible bodies, including selected waiting copies beyond the staging limit.
pub fn bodies_selected(document: &Nest3dSnapshot, rows: &[Placement3d], ids: &[String]) -> Vec<Body> {
    bodies_in(document, rows, &bins_for(document, rows), ids, 0)
}

/// 📄️ The bodies on the clamped staging page, including selected copies on other pages.
pub fn bodies_on_waiting_page(document: &Nest3dSnapshot, rows: &[Placement3d], ids: &[String], page: u32) -> Vec<Body> {
    bodies_in(document, rows, &bins_for(document, rows), ids, page)
}

/// 🪆️ The displayed bodies using exactly the captured linked geometry.
pub fn bodies_on_waiting_page_with_children(document: &Nest3dSnapshot, rows: &[Placement3d], ids: &[String], page: u32, children: &ViewerChildMeshes) -> Vec<Body> {
    bodies_in_with(document, rows, &bins_for_with(document, rows, Some(children)), ids, page, Some(children))
}

fn rotated_mesh_bounds(positions: &[f64], rotation: [f64; 4]) -> (V3, V3) {
    positions.chunks_exact(3).fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(min, max), point| {
        let turned = rotate(rotation, [point[0], point[1], point[2]]);
        ([0, 1, 2].map(|i| min[i].min(turned[i])), [0, 1, 2].map(|i| max[i].max(turned[i])))
    })
}

fn bodies_in(document: &Nest3dSnapshot, rows: &[Placement3d], bins: &[Bin], ids: &[String], page: u32) -> Vec<Body> {
    bodies_in_with(document, rows, bins, ids, page, None)
}

type PartGeometry<'a> = ((V3, V3), Option<std::borrow::Cow<'a, [f64]>>);

fn part_geometry<'a>(part: &'a Part3d, children: Option<&'a ViewerChildMeshes>) -> Option<PartGeometry<'a>> {
    match &part.shape {
        Shape3d::Box { width, depth, height } => Some((([0.0; 3], [*width, *depth, *height]), None)),
        Shape3d::Mesh { positions, indices } => {
            crate::io::mesh_formats::Mesh::validate_buffers(positions, indices).ok()?;
            Some((export::bounds(positions), Some(std::borrow::Cow::Borrowed(positions.as_slice()))))
        }
        Shape3d::MeshChild { .. } if children.is_some() => {
            let mesh = children?.parts.get(&part.id)?;
            Some((export::bounds(&mesh.positions), Some(std::borrow::Cow::Borrowed(mesh.positions.as_slice()))))
        }
        _ => {
            let mesh = export::part_mesh(part).ok()?;
            Some((export::bounds(&mesh.positions), Some(std::borrow::Cow::Owned(mesh.positions))))
        }
    }
}

fn bodies_in_with(document: &Nest3dSnapshot, rows: &[Placement3d], bins: &[Bin], ids: &[String], page: u32, children: Option<&ViewerChildMeshes>) -> Vec<Body> {
    projected_bodies(document, rows, bins, Some((ids, page)), children)
}

fn projected_bodies(document: &Nest3dSnapshot, rows: &[Placement3d], bins: &[Bin], waiting_page: Option<(&[String], u32)>, children: Option<&ViewerChildMeshes>) -> Vec<Body> {
    let parts: BTreeMap<_, _> = document.parts.iter().enumerate().map(|(index, part)| (part.id.as_str(), (index, part))).collect();
    let mut geometry = BTreeMap::new();
    let mut bin_index = BTreeMap::new();
    for bin in bins {
        bin_index.entry((bin.container_id.as_str(), bin.copy)).or_insert(bin.offset);
    }
    let mut mesh_extents = BTreeMap::new();
    let mut out: Vec<Body> = rows
        .iter()
        .filter_map(|row| {
            let offset = *bin_index.get(&(row.container_id.as_str(), row.container_copy))?;
            let &(part, source) = parts.get(row.part_id.as_str())?;
            let (local, positions) = geometry.entry(part).or_insert_with(|| part_geometry(source, children)).as_ref()?;
            let (min, max) = if let Some(positions) = positions {
                let q = [row.pose.qx, row.pose.qy, row.pose.qz, row.pose.qw];
                let (min, max) = if q[..3] == [0.0; 3] && q[3].abs() == 1.0 {
                    *local
                } else {
                    let key = q.map(|value| if value == 0.0 { 0 } else { value.to_bits() });
                    *mesh_extents.entry((part, key)).or_insert_with(|| rotated_mesh_bounds(positions, q))
                };
                let at = [row.pose.x, row.pose.y, row.pose.z];
                ([0, 1, 2].map(|i| min[i] + at[i] + offset[i]), [0, 1, 2].map(|i| max[i] + at[i] + offset[i]))
            } else {
                posed_bounds(*local, &row.pose, offset)
            };
            Some(Body { id: key_id(&row.placement_key()), part, row: row.clone(), staged: false, offset, min, max })
        })
        .collect();
    let Some((ids, page)) = waiting_page else { return out };
    let width = bins.iter().map(|bin| bin.max[0]).fold(1000.0, f64::max);
    let (mut x, mut y, mut deepest) = (0.0_f64, -GAP, 0.0_f64);
    let taken: BTreeSet<(&str, u32)> = rows.iter().map(|row| (row.part_id.as_str(), row.copy)).collect();
    let page = page.min(page_count(waiting_count(document, &taken)) - 1);
    let mut waiting = waiting_slice(document, &taken, u64::from(page) * STAGE_SHOWN as u64, STAGE_SHOWN, semio_s_plugin_nest_spatial::problem::INSTANCE_LIMIT);
    let mut waiting_keys: BTreeSet<_> = waiting.iter().cloned().collect();
    let selected: BTreeSet<_> = ids.iter().filter_map(|id| parse_key(id)).collect();
    let mut revealed = 0;
    for key in selected {
        if revealed == STAGE_SHOWN { break; }
        if parts.get(key.part_id.as_str()).is_some_and(|(_, part)| key.copy < part.quantity) && !taken.contains(&(key.part_id.as_str(), key.copy)) && waiting_keys.insert(key.clone()) {
            waiting.push(key);
            revealed += 1;
        }
    }
    for key in waiting {
        let Some(&(part, source)) = parts.get(key.part_id.as_str()) else { continue };
        let Some((local, _)) = geometry.entry(part).or_insert_with(|| part_geometry(source, children)).as_ref() else { continue };
        let size: V3 = [0, 1, 2].map(|i| local.1[i] - local.0[i]);
        if x > 0.0 && x + size[0] > width {
            (x, y, deepest) = (0.0, y - deepest - GAP / 2.0, 0.0);
        }
        deepest = deepest.max(size[1]);
        let pose = Pose3d { x: x - local.0[0], y: y - local.1[1], z: -local.0[2], ..Pose3d::default() };
        let (min, max) = posed_bounds(*local, &pose, [0.0; 3]);
        out.push(Body { id: key_id(&key), part, row: Placement3d { part_id: key.part_id, copy: key.copy, pose, ..Placement3d::default() }, staged: true, offset: [0.0; 3], min, max });
        x += size[0] + GAP / 2.0;
    }
    out
}

/// ⚖️ Every rule the layout breaks, judged exactly by the engine; a document without an engine problem yields none.
pub fn violations(document: &Nest3dSnapshot) -> Vec<Nest3dViolation> {
    violations_with_capture(document, None)
}

fn violations_with_capture(document: &Nest3dSnapshot, children: Option<&ViewerChildMeshes>) -> Vec<Nest3dViolation> {
    if document.placements.is_empty() { return Vec::new(); }
    problem_for_capture(document, children).map(|problem| problem.verify(&document.placements)).unwrap_or_default()
}

/// 🚨️ The ids of the copies named by a broken rule.
pub fn violating(violations: &[Nest3dViolation]) -> BTreeSet<String> {
    violations.iter().flat_map(|violation| violation.instances.iter().map(key_id)).collect()
}

fn problem_for_capture(document: &Nest3dSnapshot, children: Option<&ViewerChildMeshes>) -> Result<Nest3dProblem, crate::problem::Nest3dProblemError> {
    let Some(children) = children else { return Nest3dProblem::new(document) };
    Nest3dProblem::with_linked_meshes(document, |slot, id| {
        let meshes = match slot { LinkedMeshSlot::Part => &children.parts, LinkedMeshSlot::Container => &children.containers };
        let mesh = meshes.get(id)?;
        Some((mesh.positions.as_slice(), mesh.indices.as_slice()))
    })
}

/// 🚚️ The order the placed copies are loaded in, using exact captured geometry when available.
pub fn sequence(document: &Nest3dSnapshot, children: Option<&ViewerChildMeshes>) -> Vec<PlacementKey> {
    let order = problem_for_capture(document, children)
        .ok()
        .and_then(|problem| {
            let report = semio_s_plugin_nest_spatial::report(problem.problem(), &problem.engine_placements(&document.placements)).ok()?;
            Some(report.sequence.iter().filter_map(|instance| problem.key(*instance)).collect())
        })
        .unwrap_or_default();
    complete_sequence(&document.placements, order)
}

fn complete_sequence(rows: &[Placement3d], mut out: Vec<PlacementKey>) -> Vec<PlacementKey> {
    let mut remaining: BTreeMap<_, _> = rows.iter().map(|row| (row.placement_key(), row)).collect();
    out.retain(|key| remaining.remove(key).is_some());
    let mut rest: Vec<&Placement3d> = remaining.into_values().collect();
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
    pub used_containers: usize,
    pub report_available: bool,
    pub mass: f64,
    pub subset_volume: Option<(f64, f64)>,
    pub cargo: Vec<Cargo>,
}

/// 📊️ Counts and, per used container copy, the figures of the packing report.
fn authored_figures(document: &Nest3dSnapshot) -> Figures {
    let total: u64 = document.parts.iter().map(|part| u64::from(part.quantity)).sum();
    let placed = document.placements.len();
    let used_containers = document.placements.iter().map(|row| (row.container_id.as_str(), row.container_copy)).collect::<BTreeSet<_>>().len();
    let masses: BTreeMap<_, _> = document.parts.iter().map(|part| (part.id.as_str(), part.mass)).collect();
    let mass = document.placements.iter().filter_map(|row| masses.get(row.part_id.as_str())).sum();
    Figures { placed, unplaced: total.saturating_sub(placed as u64), used_containers, report_available: false, mass, subset_volume: None, cargo: Vec::new() }
}

/// 📊️ Figures of a document with its locally owned geometry.
pub fn figures(document: &Nest3dSnapshot) -> Figures {
    layout_audit(document, None).0
}

/// 🪆️ Audits linked geometry from the viewer's current immutable child capture.
pub fn figures_with_children(document: &Nest3dSnapshot, children: &ViewerChildMeshes) -> (Figures, Option<Vec<Nest3dViolation>>) {
    layout_audit(document, Some(children))
}

fn layout_audit(document: &Nest3dSnapshot, children: Option<&ViewerChildMeshes>) -> (Figures, Option<Vec<Nest3dViolation>>) {
    let mut figures = authored_figures(document);
    let Ok(problem) = problem_for_capture(document, children) else { return (figures, None) };
    let rows = problem.engine_placements(&document.placements);
    if rows.len() != document.placements.len() { return (figures, None); }
    let Ok((report, conflicts)) = semio_s_plugin_nest_spatial::inspect_layout(problem.problem(), &rows) else { return (figures, None) };
    let mut used = BTreeMap::new();
    for (row, placement) in document.placements.iter().zip(&rows) {
        let entry = used.entry(placement.stock).or_insert((row.container_id.as_str(), row.container_copy, 0));
        entry.2 += 1;
    }
    figures.cargo = report.containers.into_iter().filter_map(|cargo| {
        let &(id, copy, items) = used.get(&cargo.stock)?;
        let limit = document.container(id)?.max_mass;
        Some(Cargo { container_id: id.into(), copy, items, mass: cargo.mass, height: cargo.height, fill: cargo.fill,
            centre_of_mass: (cargo.mass > 0.0).then_some(cargo.centre_of_mass), overweight: limit.is_some_and(|max| cargo.mass > max) })
    }).collect();
    figures.report_available = true;
    if conflicts.is_empty() && document.rules.objective == Objective3d::SubsetSum {
        figures.subset_volume = document.rules.target_volume.map(|target| (report.packed_volume, target));
    }
    (figures, Some(conflicts.iter().map(|violation| problem.violation(violation)).collect()))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
