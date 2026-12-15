//! 🥣️ Companion tests of `semio-framework-3d-brep-queries`: companion tests of brep queries: mass properties, bounding volume and classification laws.
#![cfg(test)]

pub use semio_framework_3d_brep_queries::*;

mod w_mass_properties_tests {
    pub use semio_framework_3d_brep_queries::mass_properties::*;
    use semio_framework_3d_brep_representation::arena::{CoedgeId, VertexId};
    use semio_framework_3d_brep_representation::arena::{EdgeId, FaceId, ShellId, SolidId};
    use semio_framework_3d_brep_curve::curve_ops;
    use semio_framework_3d_brep_curve::Curve3;
    use semio_framework_3d_brep_representation::error::KernelError;
    use semio_framework_3d_brep_surface::surface_ops;
    use semio_framework_3d_brep_surface::Surface;
    use semio_framework_3d_brep_representation::topology::Body;
    use semio_framework_3d_brep_vector::predicates::{orient2d, Orient};
    use semio_framework_3d_brep_vector::{Pnt2, Pnt3, Vec3};
    use solid_measures::{area_centroid_from_moments, area_from_moments, faces_moments, mass_from_moments, shell_signed_volume, solid_bounding_box, solid_center_of_mass, solid_mass_properties, solid_mass_with_area_centroid, solid_signed_volume, solid_surface_area, solid_volume};
    use face_edge_and_solid_distance::solid_unique_edges;
    use face_edge_and_solid_distance::{closest_point_on_solid, distance_solid_solid, edge_length, face_area, solids_overlap};
    use moment_quadrature_and_triangulation::{IDX_AMX, IDX_AMY, IDX_AMZ, IDX_AREA, IDX_JXX2, IDX_JXY, IDX_JXZ, IDX_JYY2, IDX_JYZ, IDX_JZZ2, IDX_MX, IDX_MY, IDX_MZ, IDX_VOL, MOMENT_COMPONENTS, loop_moments, loop_moments_of};
    use loop_areas_and_volume_moments::{face_surface, face_volume_moments, loop_area};
    use loop_areas_and_volume_moments::face_volume_contribution;
    use uv_polygons::{loop_uv_polygon, loop_uv_polygon_with, point_in_uv_polygon};
    use uv_polygons::{coedge_sample_count, coedge_uv_sample, loop_uv_signed_area, surface_uv, unwrap_u};
    use face_samples_and_closest_point::{expand_bbox_for_surface, try_analytic_sphere_volume};
    use face_samples_and_closest_point::{closest_point_on_face, face_sample_points};
    #[path = "../../../📏mass-properties/🧪️tests/🔬️unit/🦀️.rs"]
    mod tests;
}
mod w_bounding_volume_tests {
    pub use semio_framework_3d_brep_queries::bounding_volume::*;
    use semio_framework_3d_brep_representation::contract::{Aabb, Vec3};
    use semio_framework_3d_brep_queries::mass_properties::closest_point_on_face;
    use semio_framework_3d_brep_representation::arena::{EdgeId, FaceId, SolidId};
    use semio_framework_3d_brep_curve::Curve3;
    use semio_framework_3d_brep_representation::error::KernelError;
    use semio_framework_3d_brep_surface::Surface;
    use semio_framework_3d_brep_representation::topology::Body;
    use semio_framework_3d_brep_vector::Pnt3;
    use spatial::Bvh;
    #[path = "../../../🌳bounding-volume/🧪️tests/🔬️unit/🦀️.rs"]
    mod tests;
}
mod w_classification_tests {
    pub use semio_framework_3d_brep_queries::classification::*;
    use semio_framework_3d_brep_intersect::intersect_curve_surface;
    use semio_framework_3d_brep_representation::contract::PointClassification;
    use semio_framework_3d_brep_queries::bounding_volume::{build_face_bvh, FaceBvh};
    use semio_framework_3d_brep_queries::mass_properties::closest_point_on_solid;
    use semio_framework_3d_brep_representation::arena::{FaceId, LoopId, SolidId};
    use semio_framework_3d_brep_curve::Curve3;
    use semio_framework_3d_brep_representation::error::{IntersectError, KernelError};
    use semio_framework_3d_brep_surface::{surface_ops, Surface};
    use semio_framework_3d_brep_tolerance::Iv;
    use semio_framework_3d_brep_representation::topology::{Body, Coedge};
    use semio_framework_3d_brep_vector::matrix::Frame3;
    use semio_framework_3d_brep_vector::predicates::{orient2d, Orient};
    use semio_framework_3d_brep_vector::{Pnt2, Pnt3, Vec3};
    #[path = "../../../🏷️classification/🧪️tests/🔬️unit/🦀️.rs"]
    mod tests;
}
