//! 🥣️ Companion tests of `semio-framework-3d-brep-curve`: companion tests of brep curves: bspline, bezier, curve operations and transform laws.
#![cfg(test)]

pub use semio_framework_3d_brep_curve::*;

#[path = "."]
mod w_bspline_tests {
    pub use semio_framework_3d_brep_curve::bspline::*;
    #[path = "../../🪢️bspline/🧪️tests/🔬️unit/🦀️.rs"]
    mod tests;
}
#[path = "."]
mod w_curve_ops_tests {
    pub use semio_framework_3d_brep_curve::curve_ops::*;
    use semio_framework_3d_brep_curve::bezier::RationalBezier3;
    use semio_framework_3d_brep_curve::bspline::{basis_functions, insert_knot, KnotVector};
    use semio_framework_3d_brep_curve::{Curve3, NurbsCurve3};
    use semio_framework_3d_brep_polynomial::{isolate_roots, refine_root, Bernstein, Poly};
    use semio_framework_3d_brep_vector::matrix::Frame3;
    use semio_framework_3d_brep_vector::{Pnt3, Vec3};
    #[path = "../../✂️curve-ops/🧪️tests/🔬️unit/🦀️.rs"]
    mod tests;
}
#[path = "."]
mod w_tests {
    use semio_framework_3d_brep_vector::matrix::Frame3;
    use semio_framework_3d_brep_vector::{Pnt2, Pnt3, Vec2, Vec3};
    use semio_framework_3d_brep_curve::bspline::{basis_functions, curve_derivatives_rational_with, KnotVector};
    use semio_framework_3d_brep_curve::*;
    use semio_framework_3d_brep_vector::matrix::Affine3;
    fn eval_nurbs_curve(knots: &KnotVector, controls: &[Pnt3], weights: &[f64], t: f64) -> Pnt3 {
        curve_ops::eval_nurbs_curve3(&NurbsCurve3 { knots: knots.clone(), controls: controls.to_vec(), weights: weights.to_vec() }, t)
    }
    #[path = "../🔬️unit/🦀️.rs"]
    mod tests;
}
#[path = "."]
mod w_transform_tests {
    use semio_framework_3d_brep_vector::matrix::Frame3;
    use semio_framework_3d_brep_vector::{Pnt2, Pnt3, Vec2, Vec3};
    use semio_framework_3d_brep_curve::bspline::{basis_functions, curve_derivatives_rational_with, KnotVector};
    use semio_framework_3d_brep_curve::*;
    use semio_framework_3d_brep_vector::matrix::Affine3;
    #[path = "../🔬️transform/🦀️.rs"]
    mod transform_tests;
}
#[path = "."]
mod w_bezier_tests {
    pub use semio_framework_3d_brep_curve::bezier::*;
    use semio_framework_3d_brep_vector::{Pnt2, Pnt3};
    #[path = "../../🎢️bezier/🧪️tests/🔬️unit/🦀️.rs"]
    mod tests;
}
