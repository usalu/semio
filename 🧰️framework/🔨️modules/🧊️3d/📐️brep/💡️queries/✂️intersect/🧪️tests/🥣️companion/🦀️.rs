//! 🥣️ Companion tests of `semio-framework-3d-brep-intersect`: companion tests of brep intersection: surface, curve and numerics laws.
#![cfg(test)]

pub use semio_framework_3d_brep_intersect::*;

#[path = "."]
mod w_surface_surface_tests {
    pub use semio_framework_3d_brep_intersect::surface_surface::*;
    use semio_framework_3d_brep_representation::contract::ParamDomain;
    use semio_framework_3d_brep_curve::Curve3;
    use semio_framework_3d_brep_representation::error::IntersectError;
    use semio_framework_3d_brep_surface::Surface;
    use semio_framework_3d_brep_vector::matrix::Frame3;
    use semio_framework_3d_brep_vector::{Pnt3, Vec3};
    #[path = "../../🏄️surfaces/🏄️surface-surface/🧪️tests/🔬️unit/🦀️.rs"]
    mod tests;
}
#[path = "."]
mod w_curve_surface_tests {
    pub use semio_framework_3d_brep_intersect::curve_surface::*;
    use semio_framework_3d_brep_curve::Curve3;
    use semio_framework_3d_brep_representation::error::IntersectError;
    use semio_framework_3d_brep_surface::Surface;
    use semio_framework_3d_brep_vector::matrix::Frame3;
    use semio_framework_3d_brep_vector::{Pnt3, Vec3};
    #[path = "../../➿️curve-surface/🧪️tests/🔬️unit/🦀️.rs"]
    mod tests;
}
#[path = "."]
mod w_curve_curve_tests {
    pub use semio_framework_3d_brep_intersect::curve_curve::*;
    use semio_framework_3d_brep_curve::Curve3;
    use semio_framework_3d_brep_vector::matrix::Frame3;
    use semio_framework_3d_brep_vector::{Pnt3, Vec3};
    #[path = "../../➰️curve-curve/🧪️tests/🔬️unit/🦀️.rs"]
    mod tests;
}
