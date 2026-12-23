//! 🛠️ Direct operators of the Flow BRep extension: one [`Operator`] per kernel operation, with the direct route that steps
//! the ones behind which a staged plan exists. The extension registers them.

use semio_s_spatial_kernel_semio_session::*;
use semio_os_flow_mesh::*;
use neural_engine::{channel_output, Dictionary, EvalError, Operator, Value};
use semio_framework_3d_brep_boolean::BooleanOp;
use semio_framework_3d_brep_engine::BrepKernel;
use semio_s_plugin_flow_brep_mesh::retire_geometry_capture;
use semio_s_plugin_flow_brep_modelling::staged;
use semio_s_plugin_flow_brep_original_jobs as original_jobs;

macro_rules! hold_created_geometry {
    ($field:tt) => {
        fn evaluate_held(&self, input: &Dictionary) -> (Result<Dictionary, EvalError>, Vec<String>) {
            semio_s_spatial_kernel_semio_session::recording_created(|| self.evaluate(input))
        }

        fn release_held(&self, held: &mut Vec<String>) {
            while let Some(handle) = held.pop() {
                let _ = self.$field.dispose_geometry(&handle);
            }
        }
    };
}

macro_rules! geo_operation {
    ($name:ident, $channel:literal, |$k:ident, $i:ident| $expr:expr $(, $retained:ident)?) => {
        pub struct $name(pub SessionCapture);
        impl Operator for $name {
            geo_operation!(@plan $name $($retained)?);
            retire_geometry_capture!(0);
            fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
                self.0.with_kernel(|$k| {
                    let $i = input;
                    let handle = $expr.map_err(|error| map_kernel_error(&error))?;
                    Ok(channel_output($channel, geometry_dict($k, &handle)?))
                })
            }
        }
    };
    (@plan $name:ident $retained:ident) => { retained_geometry_job!($retained); };
    (@plan $name:ident) => {
        hold_created_geometry!(0);

        fn step_plan(&self, input: Dictionary, grant: semio_framework_value::RetainedCloneGrant) -> Result<(neural_engine::OperatorPlanAdmission, semio_framework_value::RetainedCloneProgress), (EvalError, Dictionary)> {
            let route = match direct_route::plan(stringify!($name)) {
                Some(plan) => neural_engine::DirectRoute::Stepped(Box::new(staged::Staged::new(&self.0, plan))),
                None => neural_engine::DirectRoute::Whole(Box::new(Self(self.0.capture()))),
            };
            neural_engine::admit_route(route, input, grant)
        }

        fn next_plan_copy_byte_demand(&self, _: &Dictionary) -> Result<usize, semio_framework_value::ValueError> { Ok(std::mem::size_of::<Session>()) }
        fn next_plan_capacity_byte_demand(&self, _: &Dictionary, _: usize) -> Result<usize, semio_framework_value::ValueError> { Ok(neural_engine::direct_route_bytes(direct_route::operator_bytes::<Self>())) }
        fn next_plan_release_byte_demand(&self, _: &Dictionary) -> Result<usize, semio_framework_value::ValueError> { Ok(0) }
        fn next_plan_depth_demand(&self, _: &Dictionary) -> Result<usize, semio_framework_value::ValueError> { Ok(1) }
    };
}

// 🔓️ `num_operation!`/`text_operation!` back exclusively `&self` `BrepKernel` trait
// methods (volume/area/length/center_of_mass/distance/curve_point/curve_tangent/curve_domain/
// curve_curvature/surface_point/surface_normal/validate) — safe to route through the read lock.
macro_rules! retained_geometry_job {
    ($operation:ident) => {
        hold_created_geometry!(0);

        fn step_plan(&self, input: Dictionary, grant: semio_framework_value::RetainedCloneGrant) -> Result<(neural_engine::OperatorPlanAdmission, semio_framework_value::RetainedCloneProgress), (EvalError, Dictionary)> {
            use super::original_jobs::{GeometryOperation, OriginalGeometryJob};
            direct_route::admit(stringify!($operation), &self.0, || Box::new(Self(self.0.capture())), std::mem::size_of::<Self>(), input, grant, |input, grant| OriginalGeometryJob::admit(GeometryOperation::$operation, &self.0, input, grant))
        }

        fn next_plan_copy_byte_demand(&self, _: &Dictionary) -> Result<usize, semio_framework_value::ValueError> { Ok(std::mem::size_of::<Session>()) }
        fn next_plan_capacity_byte_demand(&self, _: &Dictionary, _: usize) -> Result<usize, semio_framework_value::ValueError> { Ok(std::mem::size_of::<super::original_jobs::OriginalGeometryJob>() + neural_engine::direct_route_bytes(direct_route::operator_bytes::<Self>())) }
        fn next_plan_release_byte_demand(&self, _: &Dictionary) -> Result<usize, semio_framework_value::ValueError> { Ok(0) }
        fn next_plan_depth_demand(&self, _: &Dictionary) -> Result<usize, semio_framework_value::ValueError> { Ok(1) }
    };
}

macro_rules! num_operation {
    ($name:ident, $channel:literal, |$k:ident, $i:ident| $expr:expr $(, $retained:ident)?) => {
        pub struct $name(pub SessionCapture);
        impl Operator for $name {
            geo_operation!(@plan $name $($retained)?);
            retire_geometry_capture!(0);
            fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
                self.0.with_kernel_read(|$k| {
                    let $i = input;
                    let value = $expr.map_err(|error| map_kernel_error(&error))?;
                    Ok(channel_output($channel, number_dictionary(value)))
                })
            }
        }
    };
}

macro_rules! text_operation {
    ($name:ident, $channel:literal, |$k:ident, $i:ident| $expr:expr $(, $retained:ident)?) => {
        pub struct $name(pub SessionCapture);
        impl Operator for $name {
            geo_operation!(@plan $name $($retained)?);
            retire_geometry_capture!(0);
            fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
                self.0.with_kernel_read(|$k| {
                    let $i = input;
                    let value = $expr.map_err(|error| map_kernel_error(&error))?;
                    Ok(channel_output($channel, text_dictionary(value)))
                })
            }
        }
    };
}

#[path = "🔶️primitives-curves-surfaces-and-sweeps/🦀️.rs"]
mod primitives_curves_surfaces_and_sweeps;
pub use primitives_curves_surfaces_and_sweeps::{ArcCurve, BoxPrim, CircleCurve, ConePrim, CylinderPrim, EllipseCurve, HelicalSweep, HelixCurve, LineCurve, OffsetFace, PlanarFaceWire, PlaneSurface, RectangleWire, RegularPolygonWire, Revolve, SpherePrim, Sweep, ThickenFace, TorusPrim};
pub use primitives_curves_surfaces_and_sweeps::{
    ApproximateCurve, ConvexHullPrim, CoonsPatch, ExtrudeCurve, ExtrudeFace, InterpolateCurve, Loft,
    NurbsGridSurface, Pipe, PlanarFacePoints, PolylineWire,
};

#[path = "🔪️booleans-and-transforms/🦀️.rs"]
mod booleans_and_transforms;
pub use booleans_and_transforms::{CircularPattern, CopyShape, Cut, Fuse, GridPattern, Intersect, LinearPattern, Mirror, Rotate, RotateAbout, Scale, Translate};
pub use booleans_and_transforms::CompoundCut;

#[path = "🧲️features-intersect-evaluate-and-topology/🦀️.rs"]
mod features_intersect_evaluate_and_topology;
pub use features_intersect_evaluate_and_topology::{Chamfer, ChamferAsymmetric, CurveCurvature, CurvePoint, CurveTangent, Fillet, OffsetSolid, SurfaceNormal, SurfacePoint};
pub use features_intersect_evaluate_and_topology::{
    ChamferEdges, CompoundOf, CurveClosestParameter, CurveCurveIntersect, CurveDomain,
    CurveSurfaceIntersect, Defeature, Draft, Explode, FilletEdges, GeometryLabel, Section,
    ShellMutation, SolidShells, Split, SurfaceClosestUv, SurfaceSurfaceIntersect,
};

pub use features_intersect_evaluate_and_topology::{FilletVariableSelected, RetainedBrepDeconstruct};

#[path = "📏️measure-utilities-and-io/🦀️.rs"]
mod measure_utilities_and_io;
pub use measure_utilities_and_io::{Area, BoundingBox, CenterOfMass, ConvertToNurbs, Distance, FaceFromWire, HealSolid, Length, MassProperties, Validate, Vertex, Volume};
pub use measure_utilities_and_io::{
    ClassifyPoint, ClosestPoint, ExportDwg, ExportObj, ExportStep, ExportStl, ImportDwg, ImportObj,
    ImportStep, ImportStl, SewFaces,
};

#[path = "🛟️direct-route/🦀️.rs"]
mod direct_route;
#[cfg(feature = "testkit")]
pub use direct_route::{certified_routes_only, direct_route_is_stepped, direct_routes_only, CertifiedRoutesOnly, DirectRoutesOnly};
