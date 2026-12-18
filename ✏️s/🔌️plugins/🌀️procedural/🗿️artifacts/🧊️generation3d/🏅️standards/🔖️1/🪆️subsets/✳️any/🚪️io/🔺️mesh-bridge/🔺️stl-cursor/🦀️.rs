//! 🔺️ Bounded original triangle reads for a plain retained preview mesh.
use semio_framework_value::{retained_clone::retained_clone_grant_admits, RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_plugin::MeshData;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::stl::v_ascii::any::stl_facet_from_points;
use semio_s_artifact_stdio_stl::schema::snapshot::StlTriangle;
use std::mem::size_of;

/// 🪪️ The original session cache and its exact mutation epoch.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct MeshSource {
    pub cache: u64,
    pub epoch: u64,
}
semio_framework_value::artifact_retire_leaf!(MeshSource);

/// 🔎️ A fixed-state paid cursor over one original plain triangle mesh.
pub struct BasicStlMeshCursor {
    source: MeshSource,
    address: usize,
    phase: u8,
    position: usize,
    face: usize,
    position_count: usize,
    index_count: usize,
    normal_count: usize,
}
semio_framework_value::artifact_retire_struct!(BasicStlMeshCursor { source, address, phase, position, face, position_count, index_count, normal_count });

fn invalid(message: &'static str) -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, message)
}

impl BasicStlMeshCursor {
    /// 🌱️ Selects the basic ungrouped channel case; other meshes remain with their current owner.
    pub fn new(mesh: &MeshData, source: MeshSource) -> Result<Option<Self>, ValueError> {
        if mesh.attributes.len() != 0 || mesh.materials.len() != 0 || mesh.textures.len() != 0 || !mesh.uvs.is_empty() || !mesh.colors.is_empty() {
            return Ok(None);
        }
        if mesh.positions.is_empty() || mesh.positions.len() % 3 != 0 || mesh.positions.len() > 300_000 || mesh.indices.is_empty() || mesh.indices.len() % 3 != 0 || mesh.indices.len() > 300_000 {
            return Err(invalid("STL preview mesh has invalid triangle buffers"));
        }
        if !mesh.normals.is_empty() && mesh.normals.len() != mesh.positions.len() {
            return Err(invalid("STL preview normal buffer does not match vertices"));
        }
        Ok(Some(Self { source, address: mesh as *const MeshData as usize, phase: 0, position: 0, face: 0, position_count: mesh.positions.len(), index_count: mesh.indices.len(), normal_count: mesh.normals.len() }))
    }
    /// ✅️ The complete position and index validation has settled.
    pub fn ready(&self) -> bool {
        self.phase >= 2
    }
    /// 🔢️ The fixed number of original triangle records.
    pub fn triangle_count(&self) -> usize { self.index_count / 3 }
    /// 🏁️ Every triangle has been emitted.
    pub fn complete(&self) -> bool {
        self.phase == 3
    }
    /// 📏️ One validation or one fixed triangle turn.
    pub fn demand(&self) -> RetirementDemand {
        RetirementDemand { copy_bytes: 2 * size_of::<Self>() + 2 * size_of::<StlTriangle>() + 3 * size_of::<u32>(), depth: 1, ..Default::default() }
    }
    /// 🔁️ Rewinds only the same completed original mesh for a second funded pass.
    pub fn rewind(&mut self, mesh: &MeshData, source: MeshSource, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if self.source != source || self.address != mesh as *const MeshData as usize || mesh.positions.len() != self.position_count || mesh.indices.len() != self.index_count || mesh.normals.len() != self.normal_count { return Err(ValueError::invariant("original preview mesh source changed")); }
        if !self.complete() { return Err(ValueError::invariant("STL preview cursor is not complete")); }
        let demand = self.demand(); let grant = effect.grant();
        if grant.maximum_items == 0 || !retained_clone_grant_admits(grant, demand) || !effect.performed(1)? { return Ok(Default::default()); }
        self.phase = 0; self.position = 0; self.face = 0;
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }
    /// ▶️ Revalidates the original owner before consuming one paid turn.
    pub fn step(&mut self, mesh: &MeshData, source: MeshSource, output: &mut Option<StlTriangle>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if self.source != source || self.address != mesh as *const MeshData as usize {
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "original preview mesh source changed"));
        }
        if mesh.positions.len() != self.position_count || mesh.indices.len() != self.index_count || mesh.normals.len() != self.normal_count {
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "original preview mesh extent changed"));
        }
        if output.is_some() {
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "STL triangle output has not been consumed"));
        }
        let demand = self.demand();
        let grant = effect.grant();
        if self.complete() || grant.maximum_items == 0 || !retained_clone_grant_admits(grant, demand) || !effect.performed(1)? {
            return Ok(Default::default());
        }
        match self.phase {
            0 => {
                if !mesh.positions[self.position].is_finite() {
                    return Err(invalid("STL preview position is not finite"));
                }
                self.position += 1;
                if self.position == mesh.positions.len() {
                    self.phase = 1;
                    self.position = 0;
                }
            }
            1 => {
                if mesh.indices[self.position] as usize >= mesh.positions.len() / 3 {
                    return Err(invalid("STL preview triangle index is out of range"));
                }
                self.position += 1;
                if self.position == mesh.indices.len() {
                    self.phase = 2;
                    self.position = 0;
                }
            }
            2 => {
                let corners = &mesh.indices[self.face * 3..self.face * 3 + 3];
                if corners.iter().any(|index| *index as usize >= mesh.positions.len() / 3) { return Err(invalid("STL preview triangle index is out of range")); }
                let point = |index: u32, values: &[f32]| {
                    let at = index as usize * 3;
                    SemioPoint3 { x: values[at] as f64, y: values[at + 1] as f64, z: values[at + 2] as f64 }
                };
                let vertices = [point(corners[0], &mesh.positions), point(corners[1], &mesh.positions), point(corners[2], &mesh.positions)];
                let normals = if mesh.normals.is_empty() {
                    None
                } else {
                    let points = [point(corners[0], &mesh.normals), point(corners[1], &mesh.normals), point(corners[2], &mesh.normals)];
                    if points.iter().any(|point| !point.x.is_finite() || !point.y.is_finite() || !point.z.is_finite() || point.x * point.x + point.y * point.y + point.z * point.z <= 1e-24) {
                        return Err(invalid("STL preview normal is invalid"));
                    }
                    Some(points)
                };
                *output = Some(stl_facet_from_points(vertices, normals));
                self.face += 1;
                if self.face == mesh.indices.len() / 3 {
                    self.phase = 3;
                }
            }
            _ => return Err(ValueError::invariant("STL preview cursor phase is invalid")),
        }
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
