//! 🌐️ Shared 3D s-module: a half-edge mesh kernel, single-precision rigid-body algebra, inertia algebra and
//! BVH-accelerated collision queries. The boundary-representation kernel lives in the
//! `semio-framework-3d-brep-*` crates and scene math (camera, frustum, picking) in `semio-ui`.

// 🧬️ Derive alias for `#[value(crate = "::semio_framework_value")]` containers.
extern crate semio_framework_value_derive as value_derive;

//#region 🔖️Mesh
/// 🥽️ Half-edge mesh kernel: topology, editing ops, tessellation, UV/decimation.
#[path = "../../🥽️mesh/🦀️.rs"]
pub mod mesh;
//#endregion 🔖️Mesh

//#region 🔖️Rigid
/// 🌀️ Single-precision rigid-body algebra: vectors, points, unit quaternions and isometries.
pub use semio_framework_3d_rigid as rigid;
//#endregion 🔖️Rigid

//#region 🔖️Collision
/// 🧿️ BVH-accelerated triangle-mesh collision queries: shape intersection and winding-number point containment.
pub use semio_framework_3d_collision as collision;
//#endregion 🔖️Collision

//#region 🔖️Inertia
/// 🛞️ Principal inertia and parallel-axis algebra.
pub use semio_framework_3d_inertia as inertia;
//#endregion 🔖️Inertia

