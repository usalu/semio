//! 🥣️ Companion tests of `semio-framework-3d-brep-curve`: companion tests of brep curves: bspline, bezier, curve operations and transform laws.
#![cfg(test)]

pub use semio_framework_3d_brep_curve::*;

mod w_bspline_tests {
    pub use semio_framework_3d_brep_curve::bspline::*;
    #[path = "../../../🪢️bspline/🧪️tests/🔬️unit/🦀️.rs"]
    mod tests;
}
mod w_curve_ops_tests {
    pub use semio_framework_3d_brep_curve::curve_ops::*;
    use semio_framework_3d_brep_polynomial::{isolate_roots, refine_root, Bernstein, Poly};
    use semio_framework_3d_brep_vector::matrix::Frame3;
    use semio_framework_3d_brep_vector::{Pnt3, Vec3};
    #[path = "../../../✂️curve-ops/🧪️tests/🔬️unit/🦀️.rs"]
    mod tests;
}
mod w_tests {
    use semio_framework_3d_brep_vector::matrix::Frame3;
    use semio_framework_3d_brep_vector::{Pnt2, Pnt3, Vec2, Vec3};
    use bspline::{basis_functions, curve_derivatives_rational_with, KnotVector};
    use semio_framework_3d_brep_vector::matrix::Affine3;
    #[path = "../../🔬️unit/🦀️.rs"]
    mod tests;
}
mod w_transform_tests {
    use semio_framework_3d_brep_vector::matrix::Frame3;
    use semio_framework_3d_brep_vector::{Pnt2, Pnt3, Vec2, Vec3};
    use bspline::{basis_functions, curve_derivatives_rational_with, KnotVector};
    use semio_framework_3d_brep_vector::matrix::Affine3;
    #[path = "../../🔬️transform/🦀️.rs"]
    mod transform_tests;
}
mod w_bezier_tests {
    pub use semio_framework_3d_brep_curve::bezier::*;
    use semio_framework_3d_brep_vector::{Pnt2, Pnt3};
    #[path = "../../../🎢️bezier/🧪️tests/🔬️unit/🦀️.rs"]
    mod tests;
}
