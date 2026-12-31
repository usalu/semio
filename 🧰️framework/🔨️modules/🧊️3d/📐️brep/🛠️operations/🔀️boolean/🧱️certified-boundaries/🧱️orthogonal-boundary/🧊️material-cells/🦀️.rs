//! 🧊️ Exact reusable rectilinear material over a bounded arrangement.

use super::*;

const PLANES: usize = 8;
const INTERVALS: usize = PLANES - 1;
const CELLS: usize = INTERVALS * INTERVALS * INTERVALS;

#[derive(Clone, Copy)]
/// 💎️ Identifies only the actual material cells of a certified closed orthogonal solid.
pub struct OrthogonalCells { axes: Axes, occupied: u32, cut_roles: Option<OrthogonalCutRoles> }

#[derive(Clone, Copy)]
struct OrthogonalCutRoles { first_label: Option<u64>, count: usize, sources: [u8; FACE_COUNT], first_edge_label: Option<u64>, edge_count: usize, edge_sources: [u8; EDGE_COUNT], feature_edges: [u64; 3], cutter_count: u8 }

/// 🎨️ The operand whose exact boundary produced an orthogonal cut face.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrthogonalFaceRole { Stock, Cutter }

semio_framework_value::artifact_retire_leaf!(OrthogonalCells);

impl OrthogonalCells {
    pub(super) fn new(axes: Axes, occupied: u32, roles: Option<([u8; FACE_COUNT], usize, [u8; EDGE_COUNT], usize, [u64; 3], u8)>) -> Self {
        Self { axes, occupied, cut_roles: roles.map(|(sources, count, edge_sources, edge_count, feature_edges, cutter_count)| OrthogonalCutRoles { first_label: None, count, sources, first_edge_label: None, edge_count, edge_sources, feature_edges, cutter_count }) }
    }

    /// 🏷️ Binds the certified face ordinals to their published persistent labels.
    pub fn with_face_labels(mut self, first_label: u64) -> Self {
        if let Some(roles) = &mut self.cut_roles { roles.first_label = Some(first_label); }
        self
    }

    /// 🏷️ Binds the certified edge ordinals to their published persistent labels.
    pub fn with_edge_labels(mut self, first_label: u64) -> Self {
        if let Some(roles) = &mut self.cut_roles { roles.first_edge_label = Some(first_label); }
        self
    }

    /// 🎨️ Reads the certified source ordinal of an edge; the greatest incident face source wins.
    pub fn edge_source(&self, label: u64) -> Option<u8> {
        let roles = self.cut_roles?;
        let index = usize::try_from(label.checked_sub(roles.first_edge_label?)?).ok()?;
        (index < roles.edge_count).then(|| roles.edge_sources[index])
    }

    /// 🎨️ Reads the binary operand role of an edge.
    pub fn edge_role(&self, label: u64) -> Option<OrthogonalFaceRole> {
        self.edge_source(label).map(|source| if source == 0 { OrthogonalFaceRole::Stock } else { OrthogonalFaceRole::Cutter })
    }

    /// 🔢️ Reads the number of ordered cutters certified by this proof.
    pub fn cutter_count(&self) -> Option<u8> { self.cut_roles.map(|roles| roles.cutter_count) }

    /// 📐️ Reads whether an edge joins faces with different outward normal classes.
    pub fn edge_is_feature(&self, label: u64) -> Option<bool> {
        let roles = self.cut_roles?;
        let index = usize::try_from(label.checked_sub(roles.first_edge_label?)?).ok()?;
        if index >= roles.edge_count { return None; }
        Some(roles.feature_edges[index / 64] & (1u64 << (index % 64)) != 0)
    }

    /// 🧷️ Reports whether publication bound a cut proof to persistent face labels.
    pub fn has_face_roles(&self) -> bool { self.cut_roles.is_some_and(|roles| roles.first_label.is_some()) }

    /// 🎨️ Reads the certified source ordinal of a published face.
    pub fn face_source(&self, label: u64) -> Option<u8> {
        let roles = self.cut_roles?;
        let index = usize::try_from(label.checked_sub(roles.first_label?)?).ok()?;
        (index < roles.count).then(|| roles.sources[index])
    }

    /// 🎨️ Reads the binary operand role of a published face.
    pub fn face_role(&self, label: u64) -> Option<OrthogonalFaceRole> {
        self.face_source(label).map(|source| if source == 0 { OrthogonalFaceRole::Stock } else { OrthogonalFaceRole::Cutter })
    }

    /// 📦️ Encodes one finite stock box in the same exact material representation.
    pub fn from_box(bounds: Bounds) -> Result<Self, ValueError> {
        if !ordered(bounds) { return Err(unsupported()); }
        Ok(Self::new(std::array::from_fn(|axis| [bounds[0][axis], bounds[1][axis], f64::NAN, f64::NAN]), 1, None))
    }

    /// 📏️ Reads the single-box result only when no interior boundary remains.
    pub fn rectangular(&self) -> Option<Bounds> {
        (self.occupied == 1 && self.axes.iter().all(|planes| axis_count(planes) == 2))
            .then(|| std::array::from_fn(|side| self.axes.map(|planes| planes[side])))
    }

    /// 📍️ Finds the nearest exposed boundary point and signed distance to the closed material.
    pub fn nearest_boundary(&self, point: [f64; 3]) -> ([f64; 3], f64) {
        let mut remaining = self.occupied;
        let mut inside = false;
        let mut nearest = (point, f64::INFINITY);
        while remaining != 0 {
            let cell = decode(remaining.trailing_zeros() as usize, 3);
            remaining &= remaining - 1;
            let bounds: Bounds = std::array::from_fn(|side| std::array::from_fn(|axis| self.axes[axis][cell[axis] + side]));
            let projected = std::array::from_fn(|i| point[i].clamp(bounds[0][i],bounds[1][i]));
            inside |= projected == point;
            for (axis, outward) in (0..3).flat_map(|axis| [false, true].map(|side| (axis, side))) {
                if adjacent_cell(cell, axis, outward).is_some_and(|neighbor| self.occupied & (1 << neighbor) != 0) { continue; }
                let mut candidate = projected;
                candidate[axis] = bounds[usize::from(outward)][axis];
                let [x, y, z] = std::array::from_fn(|i| point[i] - candidate[i]);
                let distance = x.hypot(y).hypot(z);
                if distance < nearest.1 { nearest = (candidate,distance); }
            }
        }
        (nearest.0, if inside { -nearest.1 } else { nearest.1 })
    }

    fn contains(&self, low: [f64; 3], high: [f64; 3]) -> bool {
        let mut cells = [0; 3];
        for axis in 0..3 {
            let planes = &self.axes[axis];
            let count = axis_count(planes);
            let Some(cell) = planes[..count].partition_point(|&value| value <= low[axis]).checked_sub(1) else { return false; };
            if cell + 1 == count || high[axis] > planes[cell + 1] { return false; }
            cells[axis] = cell;
        }
        self.occupied & (1 << address(cells, 3)) != 0
    }

    /// 🔀️ Classifies the common grid, removes irrelevant planes and certifies one closed result.
    pub fn combine(self, other: Self, operation: BooleanOp) -> Result<OrthogonalBoundary, ValueError> {
        let certify = matches!(operation, BooleanOp::Cut) && other.rectangular().is_some() && (self.cut_roles.is_some() || self.rectangular().is_some());
        let mut counts = [0; 3];
        let planes: [[f64; PLANES]; 3] = std::array::from_fn(|axis| {
            let mut planes = [f64::NAN; PLANES];
            for value in self.axes[axis].into_iter().chain(other.axes[axis]).filter(|value| value.is_finite()) {
                if planes[..counts[axis]].contains(&value) { continue; }
                planes[counts[axis]] = value;
                counts[axis] += 1;
            }
            planes[..counts[axis]].sort_unstable_by(f64::total_cmp);
            planes
        });
        let mut bounds = [[INTERVALS; 3], [0; 3]];
        let occupied: [bool; CELLS] = std::array::from_fn(|slot| {
            let cell = decode(slot, INTERVALS);
            if (0..3).any(|axis| cell[axis] + 1 >= counts[axis]) { return false; }
            let limits = |end| std::array::from_fn(|axis| planes[axis][cell[axis] + end]);
            let (low, high) = (limits(0), limits(1));
            let (a, b) = (self.contains(low, high), other.contains(low, high));
            let keep = match operation { BooleanOp::Unite => a || b, BooleanOp::Cut => a && !b, BooleanOp::Intersect => a && b };
            if keep {
                for axis in 0..3 {
                    bounds[0][axis] = bounds[0][axis].min(cell[axis]);
                    bounds[1][axis] = bounds[1][axis].max(cell[axis] + 1);
                }
            }
            keep
        });
        if bounds[1][0] == 0 { return Err(empty_result()); }
        let mut slots = [[0; 4]; 3];
        let mut axes = [[f64::NAN; 4]; 3];
        for axis in 0..3 {
            let first = bounds[0][axis];
            let last = bounds[1][axis];
            let breaks = |plane| {
                occupied.iter().enumerate().any(|(slot, &active)| {
                    let mut cell = decode(slot, INTERVALS);
                    if cell[axis] != plane { return false; }
                    cell[axis] -= 1;
                    active != occupied[address(cell, INTERVALS)]
                })
            };
            for (next, plane) in std::iter::once(first).chain((first + 1..last).filter(|&plane| breaks(plane) || (certify && self.axes[axis].contains(&planes[axis][plane])))).chain(std::iter::once(last)).enumerate() {
                let target = axes[axis].get_mut(next).ok_or_else(|| ValueError::literal(
                    semio_framework_value::ValueRefusalKind::OwnershipLimit, "original orthogonal Boolean exceeds four material planes per axis",
                ))?;
                *target = planes[axis][plane];
                slots[axis][next] = plane;
            }
        }
        let mut result = OrthogonalBoundary::from_cells(axes, |_, cell| occupied[address(std::array::from_fn(|axis| slots[axis][cell[axis]]), INTERVALS)])?;
        if certify {
            let prior = OrthogonalBoundary::from_cells(self.axes, |_, cell| self.occupied & (1 << address(cell, 3)) != 0)?;
            let tool = OrthogonalBoundary::from_cells(other.axes, |_, cell| other.occupied & (1 << address(cell, 3)) != 0)?;
            let count = self.cut_roles.map_or(0, |roles| roles.cutter_count).checked_add(1).ok_or_else(unsupported)?;
            let mut sources = [0; FACE_COUNT];
            for (index, face) in result.faces[..result.faces_used].iter().enumerate() {
                let covers = |boundary: &OrthogonalBoundary, candidate: &Quad, opposite: bool| {
                    if candidate.axis != face.axis || candidate.positive != (face.positive != opposite) { return false; }
                    let axis = usize::from(face.axis);
                    let corners = |shape: &OrthogonalBoundary, quad: &Quad| quad.vertices.map(|id| {
                        let point = decode(usize::from(shape.vertices[usize::from(id)]), 4);
                        std::array::from_fn::<_, 3, _>(|i| shape.axes[i][point[i]])
                    });
                    let a = corners(&result, face);
                    let b = corners(boundary, candidate);
                    a[0][axis] == b[0][axis] && (0..3).filter(|&i| i != axis).all(|i| {
                        let lo = b.iter().map(|p| p[i]).fold(f64::INFINITY, f64::min);
                        let hi = b.iter().map(|p| p[i]).fold(f64::NEG_INFINITY, f64::max);
                        a.iter().all(|p| p[i] >= lo && p[i] <= hi)
                    })
                };
                if let Some(old) = prior.faces[..prior.faces_used].iter().position(|candidate| covers(&prior, candidate, false)) {
                    sources[index] = self.cut_roles.map_or(0, |roles| roles.sources[old]);
                } else if tool.faces[..tool.faces_used].iter().any(|candidate| covers(&tool, candidate, true)) {
                    sources[index] = count;
                } else {
                    return Err(ValueError::invariant("orthogonal cut face has no proven source"));
                }
            }
            result.cut_sources = Some((sources, count));
        }
        Ok(result)
    }
}
