//! 🧵️ The face level units of the exact boolean: refusals, bounds and tolerance, point classification, the containment proof,
//! the imprint of face pairs, coincidence and selection, and the stitch of the kept faces into shells and solids. The boolean
//! crate above drives them.

use std::collections::{HashMap, HashSet};
use semio_framework_3d_brep_construction::euler::{add_shell, add_solid, make_edge, make_vertex, splice_boundary_vertex};
use semio_framework_3d_brep_intersect::{intersect_curve_surface, IntCurve};
use semio_framework_3d_brep_construction::primitives::{make_convex_hull, solid_from_triangle_soup};
#[cfg(test)]
use semio_framework_3d_brep_construction::primitives::make_box;
use semio_framework_3d_brep_construction::staged::{drive_solid, StageOutput, StageProgress, StageStep, StagedOperation};
use semio_framework_3d_brep_construction::transform::copy_solid;
#[cfg(test)]
use semio_framework_3d_brep_construction::transform::transform_solid;
#[cfg(test)]
use semio_framework_3d_brep_vector::matrix::Affine3;
use semio_framework_3d_brep_representation::contract::{MeshTransfer, PointClassification};
use semio_framework_3d_brep_queries::bounding_volume::face_aabb;
use semio_framework_3d_brep_queries::mass_properties::{closest_point_on_face, face_volume_contribution, solid_bounding_box, AxisAlignedBox};
use semio_framework_3d_brep_tessellation::tessellate_solid;
use semio_framework_3d_brep_representation::arena::{CoedgeId, EdgeId, FaceId, LoopId, ShellId, SolidId, VertexId};
use semio_framework_3d_brep_curve::curve_ops::closest_parameter;
use semio_framework_3d_brep_curve::Curve2;
use semio_framework_3d_brep_representation::error::{BooleanError, IntersectError, KernelError};
use semio_framework_3d_brep_surface::surface_ops::closest_uv;
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_tolerance::Tol;
use semio_framework_3d_brep_representation::topology::history::OpRecorder;
use semio_framework_3d_brep_representation::topology::Body;
use semio_framework_3d_brep_vector::{Pnt2, Pnt3, Vec2, Vec3};
use semio_framework_3d_brep_boolean_arrangement::{self as arrangement, clip_endpoint_snapping, clip_intcurve_to_faces, curve3_extent, intcurve_finite_bracket, point_in_face_uv_periodic, unwrap_to, Pending};
use clip_endpoint_snapping::{boundary_touch_parameters, pcurve_for_clip};
pub use semio_framework_3d_brep_boolean_certified::BooleanOp;

#[path = "🚫️refusal/🦀️.rs"]
pub mod refusal;
#[path = "📏️aabb-math/🦀️.rs"]
pub mod aabb_math;
#[path = "🎯️point-probe/🦀️.rs"]
pub mod point_probe;
#[path = "🫙️containment/🦀️.rs"]
pub mod containment;
#[path = "🖇️imprint-face-pairs/🦀️.rs"]
pub mod imprint_face_pairs;
#[path = "🔗️imprint-vertices-and-edges/🦀️.rs"]
pub mod imprint_vertices_and_edges;
#[path = "🏷️classification-and-coincidence/🦀️.rs"]
pub mod classification_and_coincidence;
#[path = "🧵️stitch-and-cleanup/🦀️.rs"]
pub mod stitch_and_cleanup;
#[path = "👁️mesh-preview-and-shell-helpers/🦀️.rs"]
pub mod mesh_preview_and_shell_helpers;
use refusal::{BooleanRefusal};
use aabb_math::{aabb_overlap, model_tolerance};
use point_probe::{PointProbe, local_point_in_solid};
use containment::{Containment};
use imprint_face_pairs::{ImprintTarget, ImprintState, imprint_face_pair, CrossState, split_crossing_pieces};
use imprint_vertices_and_edges::{welded_imprint_vertex, build_imprint_edge, coincident_boundary_edge, boundary_vertex_at, boundary_subedge, unify_closed_boundary_vertices, unify_boundary_edges, oriented_prange};
use classification_and_coincidence::{sample_loop_uv, keep_face, flip_face};
use stitch_and_cleanup::{remove_solid_and_orphans};
use mesh_preview_and_shell_helpers::{outer_faces, face_vertex_positions, face_probe_points};

// #region 🔖️Validate

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
/// 📏️ Refuses a tolerance that is not positive and finite.
pub fn require_tol(tol: f64) -> Result<(), KernelError> {
    if tol.is_finite() && tol > 0.0 {
        Ok(())
    } else {
        Err(KernelError::InvalidInput("tolerance must be positive and finite".into()))
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
/// 🔎️ Refuses a solid the body does not hold.
pub fn require_solid(body: &Body, solid: SolidId) -> Result<(), KernelError> {
    if body.solids.get(solid).is_some() {
        Ok(())
    } else {
        Err(KernelError::MissingEntity(format!("solid {solid}")))
    }
}

// #endregion 🔖️Validate
