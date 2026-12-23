//! 🥣️ Companion tests of `semio-framework-3d-mesh-clipping`: companion tests of mesh clipping laws.
#![cfg(test)]

pub use semio_framework_3d_mesh_clipping::*;

#[path = "."]
mod w_tests {
    use semio_framework_3d_mesh_contract::{Vec3,MeshKernelError,MeshResult,MeshPolygonSoup as Soup,MeshSourceVertex as SourceVertex,MeshRankedEdge as Ranked};
    use semio_framework_mesh_engine::{HistoryFoldIndex,HistoryFoldSet};
    use std::{cmp::Reverse,collections::BinaryHeap};
    use semio_framework_3d_mesh_clipping::{mesh_clip_edge,MeshClipJob,MeshConvexDifference,MeshConvexIntersection,MeshConvexUnion};
    use semio_framework_3d_mesh_contract::{MeshConvexIntersectionStep,MeshIntersectionSolid,MeshIntersectionFace};
    #[path = "../🦀️.rs"]
    mod tests;
}
