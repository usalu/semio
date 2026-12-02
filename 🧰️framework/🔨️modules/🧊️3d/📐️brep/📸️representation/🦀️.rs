//! 📸️ Boundary-representation topology of the 3D kernel: the `Body` topology with its seed,
//! history, reachability and compaction, kernel errors, and the re-exports of the arena (`semio-framework-3d-brep-arena`) and the neutral kernel contract (`semio-framework-3d-brep-contract`). Polynomials,
//! vectors, tolerances, curves, surfaces, arena and contract are their own crates (`semio-framework-3d-brep-{polynomial,vector,tolerance,curve,surface,arena,contract}`).
//!
//! Crate cut of `semio-framework-3d` (wave E4, `📓️2026-10-14-wave-e4-3d-architect-bim.md`).

extern crate semio_framework_value_derive as value_derive;
pub use semio_framework_3d_brep_arena as arena;
pub use semio_framework_3d_brep_contract as contract;
#[path = "🚨️error/🦀️.rs"]
pub mod error;
#[path = "🕸️topology/🦀️.rs"]
pub mod topology;

//#region 🧪️TestSupport
#[cfg(test)]
pub(crate) use semio_framework_3d_testing_support as test_support;
//#endregion 🧪️TestSupport
