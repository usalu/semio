//! 📐️ A bounded indexed BRep preview borrowing the exact admitted BRep snapshot.

use super::{BrepSurface, Frame, Refusal, SemioBrepSnapshot, Unit, bounded_direct_glb::{ExactLines, GLB_CAP, LINEWORK_LIMIT, MAX_STAGED_EDGES, PLAN_WORK, PreviewGeometry}, validate_planar_snapshot};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};

const MAX_SOURCE_CORNERS: usize = 64;
pub(super) const MAX_PREVIEW_VERTICES: usize = 96;
pub(super) const MAX_INDICES: usize = 450;

fn invalid() -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, "Unsupported or invalid inline BRep geometry") }

#[derive(semio_framework_value::RetireOwned)]
pub(super) struct PlanarPlan {
    source: usize,
    revision: u64,
    unit: u8,
    frame: u8,
    planar: bool,
    line_count: usize,
    positions: [[f32; 3]; MAX_PREVIEW_VERTICES],
    normals: [[f32; 3]; MAX_PREVIEW_VERTICES],
    indices: [u8; MAX_INDICES],
    vertices: usize,
    index_count: usize,
}

impl PlanarPlan {
    /// 🎟️ Validates the bounded BRep profile and builds its indexed mesh under one grant.
    pub(super) fn prepare(
        source: &SemioBrepSnapshot, revision: u64, unit: Unit, frame: Frame,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<(Option<Self>, RetainedCloneProgress), ValueError> {
        let copy_bytes = size_of::<Option<Self>>();
        let demand = RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
        if !effect.funds(demand, 1)? || effect.remaining_work_units()? < PLAN_WORK || !effect.performed(PLAN_WORK)? {
            return Ok((None, Default::default()));
        }
        if source.faces.len() > 16 || source.loops.len() > MAX_SOURCE_CORNERS / 3 || source.vertices.len() > MAX_SOURCE_CORNERS
            || source.edges.len() > MAX_SOURCE_CORNERS || source.coedges.len() > MAX_SOURCE_CORNERS
            || source.loops.iter().map(|ring| ring.edges.len()).try_fold(0usize, usize::checked_add).is_none_or(|corners| corners > MAX_SOURCE_CORNERS)
        {
            return Err(invalid());
        }
        let mut plan = Self {
            source: std::ptr::from_ref(source) as usize, revision,
            unit: if unit == Unit::Metre { 1 } else { 2 }, frame: if frame == Frame::YUp { 1 } else { 2 },
            planar: !source.edges.is_empty() && source.edges.len() <= MAX_STAGED_EDGES && source.faces.iter().all(|face| matches!(&face.surface, BrepSurface::Plane { .. })),
            line_count: source.edges.len(), positions: [[0.0; 3]; MAX_PREVIEW_VERTICES],
            normals: [[0.0; 3]; MAX_PREVIEW_VERTICES], indices: [0; MAX_INDICES], vertices: 0, index_count: 0,
        };
        let scale = if unit == Unit::Metre { 1.0 } else { 0.001 };
        let frame_point = |[x, y, z]: [f64; 3]| match frame { Frame::YUp => [x, y, z], Frame::ZUp => [x, z, -y] };
        let mut append = |points: &[[f64; 3]], triangles: &[[u32; 3]], normal: &dyn Fn(usize) -> [f64; 3], curved: bool| {
            if points.len() > MAX_PREVIEW_VERTICES - plan.vertices || triangles.len() > (MAX_INDICES - plan.index_count) / 3 {
                return Err(Refusal::Topology);
            }
            let base = plan.vertices;
            for (index, point) in points.iter().enumerate() {
                let exact = frame_point(*point).map(|axis| axis * scale);
                let position = exact.map(|axis| axis as f32);
                let orientation = frame_point(normal(index)).map(|axis| axis as f32);
                if position.iter().chain(&orientation).any(|axis| !axis.is_finite()) { return Err(Refusal::Topology); }
                if curved {
                    let delta: [f64; 3] = std::array::from_fn(|axis| exact[axis] - f64::from(position[axis]));
                    if delta[0].hypot(delta[1]).hypot(delta[2]) > super::conic_trims::CHORDAL_DEFLECTION * scale * 0.5 {
                        return Err(Refusal::Topology);
                    }
                }
                plan.positions[base + index] = position;
                plan.normals[base + index] = orientation;
            }
            plan.vertices += points.len();
            for triangle in triangles {
                if triangle.iter().any(|index| *index as usize >= points.len()) { return Err(Refusal::Topology); }
                let mut indices = triangle.map(|index| base as u32 + index);
                let [a, b, c] = indices.map(|index| plan.positions[index as usize].map(f64::from));
                let normals = indices.map(|index| plan.normals[index as usize].map(f64::from));
                let u: [f64; 3] = std::array::from_fn(|axis| b[axis] - a[axis]);
                let v: [f64; 3] = std::array::from_fn(|axis| c[axis] - a[axis]);
                let alignment = (0..3).map(|axis| {
                    let i = (axis + 1) % 3;
                    let j = (axis + 2) % 3;
                    let normal = normals.iter().map(|normal| normal[axis]).sum::<f64>();
                    (u[i] * v[j] - u[j] * v[i]) * normal
                }).sum::<f64>();
                if !alignment.is_finite() || alignment == 0.0 { return Err(Refusal::Topology); }
                if alignment < 0.0 { indices.swap(1, 2); }
                plan.indices[plan.index_count..plan.index_count + 3].copy_from_slice(&indices.map(|index| index as u8));
                plan.index_count += 3;
            }
            Ok(())
        };

        if source.faces.iter().all(|face| matches!(&face.surface, BrepSurface::Plane { .. })) {
            validate_planar_snapshot(source, |face, points, triangles| {
                let BrepSurface::Plane { normal, .. } = &face.surface else { return Err(Refusal::Topology); };
                let length = normal.x.hypot(normal.y).hypot(normal.z);
                let sign = if face.orientation { 1.0 } else { -1.0 };
                let normal = [normal.x, normal.y, normal.z].map(|axis| axis * sign / length);
                append(points, triangles, &|_| normal, false)
            }).map_err(|_| invalid())?;
        } else {
            let mesh = if source.faces.len() == 1 {
                super::axial_sheet::bounded_axial_sheet(source, MAX_PREVIEW_VERTICES, MAX_INDICES / 3)
            } else {
                super::mixed_shell::indexed_shell(source, MAX_PREVIEW_VERTICES, MAX_INDICES / 3)
            }.map_err(|_| invalid())?;
            append(&mesh.positions, &mesh.triangles, &|index| mesh.normals[index], true).map_err(|_| invalid())?;
        }
        Ok((Some(plan), RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() }))
    }
}

impl PreviewGeometry for PlanarPlan {
    fn matches(&self, source: &SemioBrepSnapshot, revision: u64) -> bool {
        self.source == std::ptr::from_ref(source) as usize && self.revision == revision
    }
    fn drawing_lines(&self, source: &SemioBrepSnapshot) -> Option<ExactLines> {
        self.planar.then(|| ExactLines::from_snapshot(source, self.unit, self.frame)).flatten()
    }
    fn admits_drawing_lines(&self, carrier_extent: usize) -> bool {
        const OVERHEAD: usize = 28 + 2048 + 6 + LINEWORK_LIMIT;
        self.planar && self.line_count <= 6 && carrier_extent.checked_add(OVERHEAD).and_then(|n| n.checked_add(self.vertices * 24))
            .and_then(|n| n.checked_add(self.index_count * 4)).is_some_and(|n| n <= GLB_CAP)
    }
    fn staged_linework(&self, source: &SemioBrepSnapshot) -> Option<(u8, u8)> {
        (self.planar && self.line_count > 6 && self.line_count <= MAX_STAGED_EDGES && source.edges.len() == self.line_count && source.vertices.len() <= 64)
            .then_some((self.unit, self.frame))
    }
    fn vertices(&self) -> usize { self.vertices }
    fn indices(&self) -> usize { self.index_count }
    fn position(&self, index: usize) -> Option<[f32; 3]> { self.positions[..self.vertices].get(index).copied() }
    fn normal(&self, index: usize) -> Option<[f32; 3]> { self.normals[..self.vertices].get(index).copied() }
    fn index(&self, index: usize) -> Option<u32> { self.indices[..self.index_count].get(index).copied().map(u32::from) }
}
