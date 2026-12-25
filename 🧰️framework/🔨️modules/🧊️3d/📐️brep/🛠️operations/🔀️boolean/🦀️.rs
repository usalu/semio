//! 🔀 Exact imprint→classify→select→stitch boolean pipeline for solids bounded by planes,
//! cylinders, cones, spheres and tori (and NURBS via [`semio_framework_3d_brep_intersect`]'s marching SSI): face-pair
//! candidates via AABB overlap → [`semio_framework_3d_brep_intersect::intersect_surface_surface`] (W2-A) → the SSI curve's domain
//! clipped to both faces' trims → an imprint edge shared by both operands (so stitching needs no
//! fuzzy vertex welding, only shared-edge adjacency) → [`semio_framework_3d_brep_construction::euler::split_face_by_chain`]/
//! [`semio_framework_3d_brep_construction::euler::split_face_by_interior_curve`] imprint each side → every resulting piece classified
//! against the OTHER solid via [`semio_framework_3d_brep_queries::classification::point_in_solid`] → selected per [`BooleanOp`] → stitched into
//! shell(s)/solid(s) → [`semio_framework_3d_brep_validation::validate_body`]. No tessellate→triangle-soup rebuild on this path — the
//! old mesh pipeline survives only as the explicit opt-in [`boolean_solid_mesh_preview`]. A
//! trivial disjoint/contained fast path and a box-specific exact-analytic fast path (both still
//! genuinely exact, not mesh-derived) run before the general engine when they apply.
//!
//! Documented scope (see `📓️w2b-booleans.md` for the full account, and this ticket's
//! `📓️boolean-kernel-2026-09-09.md` for what the 2026-09-09 pass changed): the general imprint
//! engine handles curves that are fully interior to both faces (closed loop → hole + new face),
//! that graze a periodic seam at one point (seam crossing), or that reach each face's boundary at
//! two points — where "a curve" now means a CHAIN of segments assembled by [`chain_open_pendings`],
//! so a segment that ends on ANOTHER segment rather than on the boundary is legal as long as the
//! chain as a whole reaches it. An imprint that lands exactly along pre-existing topology
//! subdivides and REUSES that boundary edge ([`coincident_boundary_edge`]) instead of minting a
//! duplicate. Coincident/adjacent duplicate faces on the same surface (e.g. two operands sharing a
//! face exactly) are detected and merged into one rather than kept twice.
//!
//! ♻️ Input lifetime: a boolean OWNS everything it answers with and frees nothing it did not
//! create. The general engine plans on deep copies of both operands ([`BooleanJob::new`]), every
//! fast-path branch that "returns an operand" returns a [`copy_solid`] of it, and the post-stitch
//! orphan sweep is scoped to the entities the job itself minted. The operands are read-only
//! throughout, because the evaluator above this kernel serves an unchanged input node from cache
//! and re-presents the SAME handle on the next evaluation — a boolean that consumed its inputs made
//! `sphere-box-fuse`/`sphere-cut-with-torus` answer `missing handle: <digest>` from the second
//! evaluation onwards (`📓️brep-boolean-input-lifetime-2026-09-15.md`).
//!
//! Still out of scope, surfacing as a `BooleanError` rather than a silently wrong result: a set of
//! open segments that closes into a cycle with no free end, and a clip whose endpoints fall on a
//! pole or exactly along a trim boundary — `refine_boundary` locates those only to within the
//! caller's tolerance, which is why the two procedural-3d boolean examples still fail (see the
//! ticket report's §4.3).
//!
//! Lane 4-boolean of ticket `26/07/26/NATIVE-BREP-KERNEL-AND-VCS-BREP-DOCUMENT`, rewritten from
//! the tessellate-and-classify pipeline in `26/09/03/BREP-KERNEL-DEPENDENCY-FREE-RUNTIME` wave 2
//! (W2-B) — see `📓️w2b-booleans.md`.

use std::collections::{HashMap, HashSet};

use semio_framework_3d_brep_construction::euler::{add_shell, add_solid, make_edge, make_vertex};
use semio_framework_3d_brep_construction::primitives::{make_box, merge_coplanar_planar_faces};
use semio_framework_3d_brep_construction::staged::{drive, drive_solid, StageOutput, StageProgress, StageStep, StagedOperation};
use semio_framework_3d_brep_construction::transform::{copy_solid, transform_face, transform_solid};
use semio_framework_3d_brep_vector::matrix::{Affine3, Frame3, Mat3};
use semio_framework_3d_brep_representation::contract::PointClassification;
#[cfg(test)]
use semio_framework_3d_brep_representation::contract::MeshTransfer;
use semio_framework_3d_brep_queries::bounding_volume::face_aabb;
use semio_framework_3d_brep_queries::mass_properties::{face_axis_bounds, face_volume_contribution, full_sphere_bounds, solid_bounding_box, AxisAlignedBox};
#[cfg(test)]
use semio_framework_3d_brep_queries::mass_properties::solid_volume;
#[cfg(test)]
use semio_framework_3d_brep_tessellation::tessellate_solid;
use semio_framework_3d_brep_validation::BodyValidationJob;
use semio_framework_3d_brep_representation::arena::{EdgeId, FaceId, SolidId, VertexId};
#[cfg(test)]
use semio_framework_3d_brep_curve::curve_ops::closest_parameter;
use semio_framework_3d_brep_curve::Curve2;
use semio_framework_3d_brep_representation::error::{BooleanError, KernelError};
#[cfg(test)]
use semio_framework_3d_brep_representation::error::IntersectError;
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_tolerance::Tol;
use semio_framework_3d_brep_representation::topology::history::OpRecorder;
use semio_framework_3d_brep_representation::topology::Body;
use semio_framework_3d_brep_vector::{Pnt2, Pnt3, Vec2, Vec3};

// #region 🔖️Api

pub use semio_framework_3d_brep_boolean_certified as certified_boundaries;
pub use semio_framework_3d_brep_boolean_certified::BooleanOp;
use semio_framework_3d_brep_boolean_stitch::refusal;
pub use refusal::{BooleanAdjustment, BooleanRefusal};

/// 🔀 Combines solids `a` and `b` under `op`: a trivial disjoint/contained check (two whole spheres are
/// answered exactly in every position), then a
/// box-specific exact-analytic shortcut when both operands genuinely are axis boxes, then the
/// general exact imprint→classify→select→stitch engine — never the mesh path (see
/// [`boolean_solid_mesh_preview`] for that, behind explicit opt-in). `rec` accumulates the whole
/// operation's [`semio_framework_3d_brep_representation::topology::history::OpDelta`].
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn boolean_solid(body: &mut Body, a: SolidId, b: SolidId, op: BooleanOp, tol: f64, rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
    match boolean_job(body, a, b, op, tol, rec)? {
        BooleanAdmission::Answered(id) => Ok(id),
        BooleanAdmission::Job(job) => job.run_to_completion(body, rec),
    }
}

/// 🔀 Successively cuts `tools` from `target` (folded [`BooleanOp::Cut`]). Every intermediate is a
/// solid this fold minted and nobody else can name, so it is dropped as soon as the next round
/// supersedes it — `target` and the tools, which the caller DOES name, are never touched (see
/// [`BooleanJob::new`]).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn compound_cut(body: &mut Body, target: SolidId, tools: &[SolidId], tol: f64, rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
    drive_solid(&mut BooleanFoldJob::compound_cut(body, target, tools, tol)?, body, rec)
}

/// 🔀 Exact planar section of `solid` by the plane `(origin, normal)`: one face per connected material region (see [`SectionJob`]).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn section_solid_by_plane(body: &mut Body, solid: SolidId, origin: Pnt3, normal: Vec3, tol: f64, rec: &mut OpRecorder) -> Result<Vec<FaceId>, KernelError> {
    match drive(&mut SectionJob::new(body, solid, origin, normal, tol)?, body, rec)? {
        StageOutput::Faces(faces) => Ok(faces),
        other => Err(KernelError::Operation(format!("section did not yield faces: {other:?}"))),
    }
}

/// 🔀 Exact split of `solid` by the plane `(origin, normal)` into the solid on the normal's side and the one behind it, `None` for a
/// side the plane leaves empty (see [`SplitJob`]).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn split_solid_by_plane(body: &mut Body, solid: SolidId, origin: Pnt3, normal: Vec3, tol: f64, rec: &mut OpRecorder) -> Result<(Option<SolidId>, Option<SolidId>), KernelError> {
    match drive(&mut SplitJob::new(body, solid, origin, normal, tol)?, body, rec)? {
        StageOutput::Sides([positive, negative]) => Ok((positive, negative)),
        other => Err(KernelError::Operation(format!("split did not yield two sides: {other:?}"))),
    }
}

// #endregion 🔖️Api

#[path = "⚡️fast-paths/🦀️.rs"]
mod fast_paths;
use fast_paths::screen;
use semio_framework_3d_brep_boolean_stitch::containment;
use containment::{Containment, solid_wholly_inside};

use semio_framework_3d_brep_boolean_stitch::point_probe;
use point_probe::local_point_in_solid;
#[cfg(test)]
use point_probe::PointProbe;

#[path = "🌐️whole-spheres/🦀️.rs"]
mod whole_spheres;
use whole_spheres::whole_sphere_fast_path;

use semio_framework_3d_brep_boolean_stitch::imprint_face_pairs;
use imprint_face_pairs::{imprint_face_pair, split_crossing_pieces, repoint_pending};

use semio_framework_3d_brep_boolean_arrangement::{self as arrangement, curve3_extent, issues_scoped_to_new_solids, Pending};
#[cfg(test)]
use semio_framework_3d_brep_boolean_arrangement::clip_endpoint_snapping;

#[path = "⏳️resumable-boolean-job/🦀️.rs"]
mod resumable_boolean_job;
pub use resumable_boolean_job::{BooleanAdmission, BooleanJob, BooleanPhase, BooleanProgress, BooleanStep, boolean_job};

use semio_framework_3d_brep_boolean_stitch::classification_and_coincidence;
use classification_and_coincidence::{classify_face_against_solid, keep_face, flip_face, keep_coincident_boundary, find_coincident_face_pairs};

use semio_framework_3d_brep_boolean_stitch::stitch_and_cleanup;
use stitch_and_cleanup::{group_shells, remove_solid_and_orphans, StitchInput, stitch};

use semio_framework_3d_brep_boolean_stitch::mesh_preview_and_shell_helpers;
pub use mesh_preview_and_shell_helpers::boolean_solid_mesh_preview;
use mesh_preview_and_shell_helpers::{solid_from_outer_faces, detached_copy_of_outer_faces, detached_copy_of_shells};
#[cfg(test)]
use mesh_preview_and_shell_helpers::face_vertex_positions;

#[path = "🪜️stage/🦀️.rs"]
mod stage;
use semio_framework_3d_brep_boolean_stitch::aabb_math;
pub use aabb_math::model_tolerance;
use aabb_math::{aabb_finite, aabb_dims, aabb_volume, aabb_gap, gap_1d, aabb_intersection, aabb_union, aabb_contains};
pub use stage::BooleanStage;

// #region 🔖️Jobs

#[path = "⏱️jobs/🦀️.rs"]
mod jobs;
pub use jobs::{BooleanFoldJob, MemberSplitJob, SectionJob, SetJob, SheetJob, SplitJob};

// #endregion 🔖️Jobs

// #region 🔖️Validate

use semio_framework_3d_brep_boolean_stitch::{require_solid, require_tol};

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn plane_normal(normal: Vec3) -> Result<Vec3, KernelError> {
    normal.normalized().ok_or_else(|| KernelError::InvalidInput("plane normal must be non-zero".into()))
}

// #endregion 🔖️Validate

#[cfg(test)]
pub(crate) use semio_framework_3d_testing_support as test_support;

#[cfg(test)]
#[path = "🧪️tests/🔬️screening/🦀️.rs"]
mod screening;

#[cfg(test)]
#[path = "🧪️tests/🔬️stitching/🦀️.rs"]
mod stitching;

#[cfg(test)]
#[path = "🧪️tests/🔬️differential/🦀️.rs"]
mod differential;

#[cfg(test)]
#[path = "🧪️tests/🔬️plane-cuts/🦀️.rs"]
mod plane_cuts;

#[cfg(test)]
#[path = "🧪️tests/🔬️whole-spheres/🦀️.rs"]
mod whole_sphere_cases;

#[cfg(any(test, feature = "testkit"))]
pub mod testkit {
    use super::*;
    pub fn local_point_in_solid(body: &Body, solid: SolidId, point: Pnt3, tol: f64) -> Result<PointClassification, KernelError> {
        super::local_point_in_solid(body, solid, point, tol)
    }
    pub fn keep_coincident_boundary(op: BooleanOp, aligned: bool) -> bool {
        super::keep_coincident_boundary(op, aligned)
    }
    pub fn find_coincident_face_pairs(body: &Body, faces_a: &[FaceId], faces_b: &[FaceId], tol: f64) -> Vec<(FaceId, FaceId, bool)> {
        super::find_coincident_face_pairs(body, faces_a, faces_b, tol)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️ground-pairs/🦀️.rs"]
mod ground_pairs;
