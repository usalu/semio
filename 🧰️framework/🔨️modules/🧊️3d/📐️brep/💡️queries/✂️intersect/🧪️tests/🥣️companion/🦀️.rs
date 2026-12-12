//! 🥣️ Companion tests of `semio-framework-3d-brep-intersect`: companion tests of brep intersection: surface, curve and numerics laws.
#![cfg(test)]

pub use semio_framework_3d_brep_intersect::*;

mod w_surface_surface_tests {
    pub use semio_framework_3d_brep_intersect::surface_surface::*;
    use semio_framework_3d_brep_representation::contract::ParamDomain;
    use plane_pairs::{intersect_original_analytic_surfaces, intersect_plane_plane_curve, ExactSurfaceRefusal};
    use semio_framework_3d_brep_curve::{Curve2, Curve3};
    use semio_framework_3d_brep_representation::error::IntersectError;
    use semio_framework_3d_brep_surface::Surface;
    use semio_framework_3d_brep_vector::matrix::Frame3;
    use semio_framework_3d_brep_vector::{Pnt2, Pnt3, Vec2, Vec3};
    use pcurves_and_curve_finishing::finish_intcurve;
    use plane_pairs::{plane_cone, plane_cylinder, plane_plane, plane_sphere, plane_torus, sphere_sphere};
    use conics_coaxial_and_cylinders::{coaxial_case, cylinder_cylinder};
    use conics_coaxial_and_cylinders::steinmetz;
    use marching_tracer::general_marching;
    #[path = "../../../🏄️surface-surface/🧪️tests/🔬️unit/🦀️.rs"]
    mod tests;
}
mod w_curve_surface_tests {
    pub use semio_framework_3d_brep_intersect::curve_surface::*;
    use semio_framework_3d_brep_curve::Curve3;
    use semio_framework_3d_brep_representation::error::IntersectError;
    use semio_framework_3d_brep_surface::surface_ops::closest_uv;
    use semio_framework_3d_brep_surface::Surface;
    use semio_framework_3d_brep_vector::matrix::Frame3;
    use semio_framework_3d_brep_vector::{Pnt3, Vec3};
    #[path = "../../../➿️curve-surface/🧪️tests/🔬️unit/🦀️.rs"]
    mod tests;
}
mod w_curve_curve_tests {
    pub use semio_framework_3d_brep_intersect::curve_curve::*;
    use semio_framework_3d_brep_curve::bezier::RationalBezier3;
    use semio_framework_3d_brep_curve::{Curve3, NurbsCurve3};
    use semio_framework_3d_brep_representation::error::IntersectError;
    use semio_framework_3d_brep_vector::matrix::Frame3;
    use semio_framework_3d_brep_vector::{Pnt3, Vec3};
    use original::intersect_original_curve_curve;
    use original::conic_parameter;
    #[path = "../../../➰️curve-curve/🧪️tests/🔬️unit/🦀️.rs"]
    mod tests;
}
mod w_intersection_numerics_tests {
    pub use semio_framework_3d_brep_intersect::intersection_numerics::*;
    use semio_framework_3d_brep_curve::bezier::RationalBezier3;
    use semio_framework_3d_brep_curve::bspline::{basis_functions, insert_knot, KnotVector};
    use semio_framework_3d_brep_curve::{Curve2, Curve3, NurbsCurve3};
    use semio_framework_3d_brep_representation::error::IntersectError;
    use semio_framework_3d_brep_surface::surface_ops::closest_uv;
    use semio_framework_3d_brep_surface::Surface;
    use semio_framework_3d_brep_vector::{Pnt2, Pnt3, Vec2, Vec3};
    #[path = "../../../🤝️intersection-numerics/🧪️tests/🔬️unit/🦀️.rs"]
    mod tests;
}
