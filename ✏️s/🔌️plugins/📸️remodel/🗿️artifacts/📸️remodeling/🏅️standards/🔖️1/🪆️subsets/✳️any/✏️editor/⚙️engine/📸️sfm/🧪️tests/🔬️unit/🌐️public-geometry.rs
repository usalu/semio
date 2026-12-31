//! 🌐️ Public two-view, pose and prior geometry laws.

use geometry::random::{normal, Rng};
use semio_s_artifact_remodel_remodeling_algebra::standards::v1::subsets::any::schema::algebra_internals::{vec3d_length, vec3d_normalize, vec3d_sub};
use semio_s_artifact_remodel_remodeling_camera::editor::remodeling::engine::camera::{reproject, CameraPose, Distortion, Intrinsics};
use semio_s_artifact_remodel_remodeling_feature::editor::remodeling::engine::feature::{Descriptor256, Keypoint};
use semio_s_artifact_remodel_remodeling_lie::standards::v1::subsets::any::schema::lie_internals::{Se3, Sim3, So3};
use semio_s_artifact_remodel_remodeling_optimize::standards::v1::subsets::any::schema::optimize_internals::{RansacConfig, RansacScoring};
use semio_s_artifact_remodel_remodeling_sfm::editor::remodeling::engine::sfm::*;
use semio_s_artifact_remodel_remodeling_sfm_geometry::editor::remodeling::engine::sfm::geometry::{camera_center, decompose_essential, dot3, estimate_essential, pnp_ransac, scale3, triangulate_and_validate, TwoViewModel};
use std::collections::HashMap;

type CorrByPoint = HashMap<usize, (Option<[f64; 2]>, Option<[f64; 2]>)>;

#[path = "🔀️geometry-tests/🦀️.rs"]
mod geometry_tests;
#[path = "🌐️global-and-prior-tests/🦀️.rs"]
mod global_and_prior_tests;
