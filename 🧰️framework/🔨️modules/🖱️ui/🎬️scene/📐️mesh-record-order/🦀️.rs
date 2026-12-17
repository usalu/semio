//! 📐️ Validated, ordered World3d geometry records and their retained owners.

#[path = "🧱️writer.rs"] mod writer;
#[path = "🤝️receiving.rs"] mod receiving;
pub use writer::World3dPagedMeshWriter;
pub use receiving::World3dMeshReceiving;

use crate::{World3dSnapshotFault, World3dSnapshotItem, World3dSnapshotPageKind};

/// 📐️ Checks the declared mesh and its sequential vertex and triangle records.
pub struct World3dMeshRecordOrder { mesh: u32, vertices: u32, triangles: u32, vertex: u32, triangle: u32 }
impl World3dMeshRecordOrder {
    pub fn from_header(item: &World3dSnapshotItem) -> Result<Self, World3dSnapshotFault> {
        let (mesh, _, vertices, triangles) = item.read_mesh_header(World3dSnapshotPageKind::Mesh)?;
        Ok(Self { mesh, vertices, triangles, vertex: 0, triangle: 0 })
    }
    pub fn vertex(&mut self, item: &World3dSnapshotItem) -> Result<([f64; 3], [f64; 3]), World3dSnapshotFault> {
        let (mesh, index, position, normal) = item.read_mesh_vertex(World3dSnapshotPageKind::MeshVertex)?;
        if mesh != self.mesh || index != self.vertex || index >= self.vertices || self.triangle != 0 { return Err(World3dSnapshotFault::PageState); }
        self.vertex += 1;
        Ok((position, normal))
    }
    pub fn triangle(&mut self, item: &World3dSnapshotItem) -> Result<([u32; 3], u32), World3dSnapshotFault> {
        let (mesh, index, vertices, face) = item.read_mesh_triangle(World3dSnapshotPageKind::MeshTriangle)?;
        if mesh != self.mesh || self.vertex != self.vertices || index != self.triangle || index >= self.triangles || vertices.iter().any(|v| *v >= self.vertices) { return Err(World3dSnapshotFault::PageState); }
        self.triangle += 1;
        Ok((vertices, face))
    }
    pub fn complete(&self) -> bool { self.vertex == self.vertices && self.triangle == self.triangles }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::World3dSnapshotSpan;

    #[test]
    fn ordered_mesh_records_reject_wrong_mesh_order_and_indices() {
        let header = World3dSnapshotItem::mesh_header(7, World3dSnapshotSpan { start: 0, len: 1 }, 3, 1).unwrap();
        let mut order = World3dMeshRecordOrder::from_header(&header).unwrap();
        let vertex = |mesh, index| World3dSnapshotItem::mesh_vertex(mesh, index, [0.0; 3], [0.0, 0.0, 1.0]).unwrap();
        assert!(order.vertex(&vertex(8, 0)).is_err());
        assert!(order.triangle(&World3dSnapshotItem::mesh_triangle(7, 0, [0, 1, 2], 12)).is_err());
        for index in 0..3 { order.vertex(&vertex(7, index)).unwrap(); }
        assert!(order.triangle(&World3dSnapshotItem::mesh_triangle(7, 0, [0, 1, 3], 12)).is_err());
        assert_eq!(order.triangle(&World3dSnapshotItem::mesh_triangle(7, 0, [0, 1, 2], 12)).unwrap(), ([0, 1, 2], 12));
        assert!(order.complete());
    }
}
