//! ✂️ Curve/curve, curve/surface, and surface/surface intersection math. Split into local
//! submodules under this directory (one per intersection kind; surface/surface, the shared numeric plumbing and the
//! refusals live in the lower crate `semio-framework-3d-brep-intersect-surfaces` in `🏄️surfaces`) rather than the
//! old single-file layout, once the surface/surface rewrite (exact p-curves
//! on both supports, coaxial meridian-profile solving, certified general marching) made one file
//! unwieldy — still "one compute subdir, not a 1:1 file mapping" per the `🔺️euler`/imprint
//! precedent, just mounted as real child files instead of inline `mod` blocks.
//!
//! Moved from `🧰️framework/🔨️modules/🧊️3d/📐️brep/{✂️int-cc,✂️int-cs,✂️int-ss}/🦀️.rs` in
//! ticket 26/08/12/DISSOLVE-KERNELS-AND-MODULES-INTO-EVENT-SOURCED-ARTIFACTS wave PEEL2, folded
//! into one file in `26/07/26/NATIVE-BREP-KERNEL-AND-VCS-BREP-DOCUMENT`, and rewritten/split back
//! into files in `26/09/03/BREP-KERNEL-DEPENDENCY-FREE-RUNTIME` wave 2 (W2-A) — see
//! `📓️w2a-intersections.md` for the case table, p-curve conventions, and open items.
//!
//! Crate cut of `semio-framework-3d-brep-queries` (wave E4 source admission ceiling, `📓️2026-10-14-wave-e4-3d-architect-bim.md`).

// #region 🔖️Submodules

#[path = "📦️convex-box/🦀️.rs"]
pub mod convex_box;
#[path = "➰️curve-curve/🦀️.rs"]
pub mod curve_curve;
#[path = "➿️curve-surface/🦀️.rs"]
pub mod curve_surface;
use semio_framework_3d_brep_intersect_surfaces::intersection_numerics;
pub use semio_framework_3d_brep_intersect_surfaces::{surface_surface, EvaluationRefusal, LineIntersectionRefusal};

// #endregion 🔖️Submodules

// #region 🔖️Reexports
pub use curve_curve::{intersect_curve_curve, intersect_line_line_unique, intersect_original_curve_curve, CurveContacts, CurveCurveHit};
pub use curve_surface::{intersect_curve_surface, intersect_line_plane_unique, intersect_original_curve_plane, CurveSurfaceHit};

pub use surface_surface::{intersect_original_analytic_surfaces, intersect_plane_plane_curve, intersect_surface_surface, ExactSurfaceRefusal, IntCurve, IntCurveKind};
// #endregion 🔖️Reexports
