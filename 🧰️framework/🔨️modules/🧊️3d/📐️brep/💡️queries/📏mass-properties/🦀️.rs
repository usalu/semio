//! 📏️ Divergence-theorem mass properties, axis-aligned bounds, and solid distance/classify
//! queries on `SemioBrepSnapshot`'s arena `Body`. `oracle` is a closed-form ground truth used
//! only by tests — deliberately independent of this module's own algorithms.
//!
//! Moved from `🧰️framework/🔨️modules/🧊️3d/📐️brep/{📏️measure,🔮️oracles}/🦀️.rs` in ticket
//! 26/08/12/DISSOLVE-KERNELS-AND-MODULES-INTO-EVENT-SOURCED-ARTIFACTS wave PEEL2.

// 📏 Divergence-theorem mass properties, axis-aligned bounds, and solid distance queries on [`semio_framework_3d_brep_representation::topology::Body`].

#[cfg(test)]
use semio_framework_3d_brep_representation::arena::{CoedgeId, VertexId};
use semio_framework_3d_brep_representation::arena::{EdgeId, FaceId, ShellId, SolidId};
use semio_framework_3d_brep_curve::curve_ops;
use semio_framework_3d_brep_curve::Curve3;
use semio_framework_3d_brep_representation::error::KernelError;
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_representation::topology::Body;
use semio_framework_3d_brep_vector::predicates::{orient2d, Orient};
use semio_framework_3d_brep_vector::{Pnt2, Pnt3, Vec3};
use semio_framework_3d_brep_queries_location::face_samples_and_closest_point::{face_surface, full_sphere};
pub use semio_framework_3d_brep_queries_location::face_samples_and_closest_point::{closest_point_on_face, closest_point_on_solid, face_sample_points};
pub use semio_framework_3d_brep_queries_location::oracle;
use semio_framework_3d_brep_queries_location::uv_polygons::loop_uv_polygon_with;
pub use semio_framework_3d_brep_queries_location::uv_polygons::{coedge_sample_count, coedge_uv_sample, loop_uv_signed_area, surface_uv, unwrap_u};

// #region 🔖️Types

/// 📦 Axis-aligned bounds in model space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AxisAlignedBox {
    pub min: Pnt3,
    pub max: Pnt3,
}

/// 📏 Volume, area, centroid and inertia tensor of a solid, integrated over its TRIMMED support
/// (ear-clipped UV triangulation, adaptive Gauss-Legendre per triangle — see `solid_mass_properties`),
/// with an error estimate propagated from that adaptive refinement rather than an unverified guess.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MassProperties {
    pub volume: f64,
    pub area: f64,
    pub centroid: Pnt3,
    pub inertia: [[f64; 3]; 3],
    pub error_estimate: f64,
    /// 🙃️ The face normals point inward ([`INSIDE_OUT`]): volume, centroid and inertia are those of the enclosed space.
    pub inside_out: bool,
}

/// 🚫️ A typed measurement refusal: a stable code and its English and German texts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub code: &'static str,
    pub en: &'static str,
    pub de: &'static str,
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {} / {}", self.code, self.en, self.de)
    }
}

/// 🔧️ A typed statement about what a measurement adjusted: a stable code and its English and German texts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Adjustment {
    pub code: &'static str,
    pub en: &'static str,
    pub de: &'static str,
}

/// 🙃️ The solid's face normals point inward, and its magnitude was measured.
pub const INSIDE_OUT: Adjustment = Adjustment { code: "brep.measure.inside-out", en: "The solid is inside out: the magnitude of its volume was measured", de: "Der Volumenkörper ist umgestülpt: Gemessen wurde der Betrag seines Volumens" };


// #endregion 🔖️Types

#[path = "📐️solid-mass-properties/🦀️.rs"]
mod solid_measures;
pub use solid_measures::{area_centroid_from_moments, area_from_moments, faces_moments, mass_from_moments, shell_signed_volume, solid_bounding_box, solid_center_of_mass, solid_mass_properties, solid_mass_with_area_centroid, solid_signed_volume, solid_surface_area, solid_volume, solid_volume_oriented};

#[path = "📍️face-edge-and-solid-distance/🦀️.rs"]
mod face_edge_and_solid_distance;
use face_edge_and_solid_distance::solid_unique_edges;
pub use face_edge_and_solid_distance::{distance_solid_solid, edge_length, face_area, solids_overlap};

#[path = "📐️general-distance/🦀️.rs"]
mod general_distance;
pub use general_distance::{Separation, SeparationJob, SeparationOperand};

#[path = "🧮️moment-quadrature-and-triangulation/🦀️.rs"]
mod moment_quadrature_and_triangulation;
use moment_quadrature_and_triangulation::{IDX_AMX, IDX_AMY, IDX_AMZ, IDX_AREA, IDX_JXX2, IDX_JXY, IDX_JXZ, IDX_JYY2, IDX_JYZ, IDX_JZZ2, IDX_MX, IDX_MY, IDX_MZ, IDX_VOL, MOMENT_COMPONENTS, loop_moments, loop_moments_of};

#[path = "🔁️loop-areas-and-volume-moments/🦀️.rs"]
mod loop_areas_and_volume_moments;
use loop_areas_and_volume_moments::{face_volume_moments, loop_area};
pub use loop_areas_and_volume_moments::face_volume_contribution;

#[path = "📦️axis-bounds/🦀️.rs"]
mod axis_bounds;
use axis_bounds::solid_axis_bounds;
pub use axis_bounds::{face_axis_bounds, full_sphere_bounds};

// #region 🔖️Classify
//
// 🏷️ The ray-parity classifier that used to live here was deleted (ticket
// 26/09/03/BREP-KERNEL-DEPENDENCY-FREE-RUNTIME wave W1-F): `inferences::classification::point_in_solid`
// is now the ONE authoritative point-in-solid classifier (BVH-culled, p-curve-aware trims, grazing
// retry) — see that module's docstring. `distance_solid_solid` below now calls the real classifier
// for its overlap check instead of keeping a second, coarser implementation in sync with it.
// #endregion 🔖️Classify

// #region 🔖️Tests

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

// #endregion 🔖️Tests

impl Adjustment {
    /// 📣️ This adjustment as a result notice.
    pub fn notice(self) -> semio_framework_diagnostic::notice::Notice {
        semio_framework_diagnostic::notice::Notice::new(self.code, &[], self.en, self.de)
    }
}
