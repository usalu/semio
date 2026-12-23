//! 🥣️ Companion tests of `semio-framework-3d-brep-queries`: companion tests of brep queries: mass properties, bounding volume and classification laws.
#![cfg(test)]

pub use semio_framework_3d_brep_queries::*;

#[path = "."]
mod w_mass_properties_tests {
    pub use semio_framework_3d_brep_queries::mass_properties::*;
    use semio_framework_3d_brep_representation::arena::{CoedgeId, VertexId};
    use semio_framework_3d_brep_representation::arena::{EdgeId, FaceId, SolidId};
    use semio_framework_3d_brep_curve::Curve3;
    use semio_framework_3d_brep_surface::Surface;
    use semio_framework_3d_brep_representation::topology::Body;
    use semio_framework_3d_brep_vector::{Pnt3, Vec3};
    #[path = "../../📏mass-properties/🧪️tests/🔬️unit/🦀️.rs"]
    mod tests;
}
#[path = "."]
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
    #[path = "../../📍️location/🌳bounding-volume/🧪️tests/🔬️unit/🦀️.rs"]
    mod tests;
}
