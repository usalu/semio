//! 🕸️ Bounded corner traversal for a Lowpoly component selection.

use semio_framework_3d::mesh::{EdgeId, FaceId, HalfedgeMesh, MeshKernelError, VertexId};

pub(super) enum LowpolyComponentVertexCursor {
    Endpoints([Option<VertexId>; 2]),
    Face { first: EdgeId, current: Option<EdgeId>, remaining: usize },
}

impl LowpolyComponentVertexCursor {
    /// 📌️ Captures the initial component address without collecting its vertices.
    pub(super) fn new(mesh: &HalfedgeMesh, kind: &str, component: u32) -> Result<Self, MeshKernelError> {
        match kind {
            "vertex" => Ok(Self::Endpoints([Some(VertexId(component)), None])),
            "edge" => {
                let (start, successor) = mesh.boundary_corner(EdgeId(component))?;
                let (end, _) = mesh.boundary_corner(successor)?;
                Ok(Self::Endpoints([Some(start), Some(end)]))
            }
            "face" => {
                let (first, _) = mesh.face_boundary(FaceId(component))?;
                Ok(Self::Face { first, current: Some(first), remaining: mesh.halfedge_count() })
            }
            _ => Err(MeshKernelError::InvalidHandle),
        }
    }

    /// 🛤️ Reads one addressed vertex from the same verified mesh revision.
    pub(super) fn next(&mut self, mesh: &HalfedgeMesh) -> Result<Option<VertexId>, MeshKernelError> {
        match self {
            Self::Endpoints([first, second]) => Ok(first.take().or_else(|| second.take())),
            Self::Face { first, current, remaining } => {
                let Some(corner) = current.take() else { return Ok(None) };
                if *remaining == 0 { return Err(MeshKernelError::InvalidHandle); }
                let (vertex, successor) = mesh.boundary_corner(corner)?;
                *remaining -= 1;
                *current = (successor != *first).then_some(successor);
                Ok(Some(vertex))
            }
        }
    }
}
