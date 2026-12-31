//! 🌐️ Public reconstruction and five-point geometry laws.
use geometry::random::{normal, Rng};
use semio_s_artifact_remodel_remodeling_algebra::standards::v1::subsets::any::schema::algebra_internals::{Mat3d,vec3d_length,vec3d_length as norm3,vec3d_normalize as normalize3,vec3d_sub,vec3d_sub as sub3};
use semio_s_artifact_remodel_remodeling_camera::editor::remodeling::engine::camera::{reproject,CameraPose,Distortion,Intrinsics};
use semio_s_artifact_remodel_remodeling_feature::editor::remodeling::engine::feature::{Keypoint,Match};
use semio_s_artifact_remodel_remodeling_lie::standards::v1::subsets::any::schema::lie_internals::{umeyama,Se3,Sim3,So3};
use semio_s_artifact_remodel_remodeling_optimize::standards::v1::subsets::any::schema::optimize_internals::RobustLoss;
use semio_s_artifact_remodel_remodeling_sfm::editor::remodeling::engine::sfm::*;
use semio_s_artifact_remodel_remodeling_sfm_geometry::editor::remodeling::engine::sfm::geometry::*;
use std::collections::HashMap;
type CorrByPoint=HashMap<usize,(Option<[f64;2]>,Option<[f64;2]>)>;
fn relative_pose(a:&CameraPose,b:&CameraPose)->Se3{b.0.semio_compose_rs(&a.0.inverse())}
fn rotation_error_deg(a:&So3,b:&So3)->f64{norm3(a.semio_compose_rs(&b.inverse()).log()).to_degrees()}
fn frob_norm(m:&[[f64;3];3])->f64{m.iter().flatten().map(|v|v*v).sum::<f64>().sqrt()}
#[path="🎯️five-point-public.rs"] mod five_point;
#[path="🧭️incremental-public.rs"] mod incremental;
