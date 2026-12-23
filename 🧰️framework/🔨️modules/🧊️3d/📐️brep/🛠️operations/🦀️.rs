//! 🏗️ Constructive boundary-representation operations of the 3D kernel: the checked euler editors, primitives, the
//! staged-operation contract, sewing and transforms. Booleans, sweeps and offsets/blends are their own crates above it;
//! the euler editors, the staged contract and the transforms are the `-editors` crate below it.
//!
//! Crate cut of `semio-framework-3d` (wave E4, `📓️2026-10-14-wave-e4-3d-architect-bim.md`).
pub use semio_framework_3d_brep_construction_editors::{euler, staged, transform};
#[path = "🧱️primitives/🦀️.rs"]
pub mod primitives;
#[path = "🧵️sew/🦀️.rs"]
pub mod sew;
