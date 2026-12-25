//! 🔗️ The public mesh operations: the pure editing operations and the primitives, which run on the retained modeling jobs of this crate.

pub use semio_framework_3d_mesh_operations::*;
use semio_framework_3d_mesh_operations_kernel::positive;

#[path = "../🧊️primitives/🦀️.rs"]
mod primitives;
pub use primitives::{primitive, PrimitiveKind, PrimitiveParams};

#[cfg(test)]
use semio_framework_3d_mesh_document::{EdgeId, FaceId, HalfedgeMesh, VertexId};
#[cfg(test)]
use semio_framework_3d_mesh_operations_kernel::polygon;

#[cfg(test)]
#[path = "../🧪️tests/🦀️.rs"]
mod tests;
#[cfg(test)]
#[path = "../⛽️stepping/🧪️tests/🦀️.rs"]
mod stepping_tests;
