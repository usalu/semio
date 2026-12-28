//! 🎥️ Lowpoly play app commands: the live world-3d camera pose (`setCamera`), the standard views and projections
//! (`cameraView`) and framing (`frameCamera`), and the pan and zoom of the UV view (`setCamera` with a `plane`). Config-only.

use semio_s_artifact_lowpoly_lowpoly_config::{LowpolyConfig, LowpolyConfigMutation, SetUtilityParamsEdit, SetWorldCameraEdit};
use semio_s_artifact_lowpoly_lowpoly_view::{try_build_doc, utility_params_value};
use semio_s_artifact_lowpoly_lowpoly_kit::framing::{frame_points, view_position, CAMERA_PROJECTION_PARAM, CAMERA_VIEW_PARAM, UV_CAMERA_PARAM, UV_FIT_PARAM};
use semio_s_artifact_lowpoly_lowpoly_model::axes::euler_degrees_to_quaternion;
use semio_s_artifact_lowpoly_lowpoly_model::axes::to_view;
use semio_framework_3d::mesh::{EdgeId, FaceId, VertexId};
use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::session::LowpolyScratch;
use semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
#[cfg(test)]
use serde::{Deserialize, Serialize};

//#region 🔖️SetCamera
fn with_param(config: &LowpolyConfig, key: &str, value: impl Into<serde_json::Value>) -> LowpolyConfigMutation {
    let mut params = utility_params_value(config).as_object().cloned().unwrap_or_default();
    params.insert(key.to_string(), value.into());
    LowpolyConfigMutation::SetUtilityParams(SetUtilityParamsEdit { json: serde_json::Value::Object(params).to_string() })
}

fn param(config: &LowpolyConfig, key: &str) -> String {
    utility_params_value(config).get(key).and_then(serde_json::Value::as_str).unwrap_or_default().to_string()
}

pub mod set_camera {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "set-camera")]
    pub struct SetCamera {
        #[dsl(coord)]
        pub position: Option<[f64; 3]>,
        #[dsl(coord)]
        pub target: Option<[f64; 3]>,
        pub fov: Option<f64>,
        /// 🗺️ The UV canvas's `[x, y, zoom]`; given alone.
        #[dsl(coord)]
        pub plane: Option<[f64; 3]>,
    }

    pub fn handle(payload: &SetCamera, _doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        if let Some(plane) = payload.plane {
            if !plane.iter().all(|value| value.is_finite()) || plane[2] <= 0.0 {
                return Err(Fault::from("lowpoly.camera.plane-invalid"));
            }
            return Ok(Emit::config(vec![with_param(cfg.snapshot, UV_CAMERA_PARAM, plane.to_vec())]));
        }
        let (Some(position), Some(target), Some(fov)) = (payload.position, payload.target, payload.fov) else {
            return Err(Fault::from("lowpoly.camera.pose-incomplete"));
        };
        let mut mutations = vec![LowpolyConfigMutation::SetWorldCamera(SetWorldCameraEdit { position, target, fov })];
        let view = param(cfg.snapshot, CAMERA_VIEW_PARAM);
        let orbited = view_position(&view, position, target).is_some_and(|expected| (0..3).any(|axis| (expected[axis] - position[axis]).abs() > 1e-3));
        if orbited {
            mutations.push(with_param(cfg.snapshot, CAMERA_VIEW_PARAM, ""));
        }
        Ok(Emit::config(mutations))
    }
}
//#endregion 🔖️SetCamera

//#region 🔖️CameraView
pub mod camera_view {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "camera-view")]
    pub struct CameraView {
        pub view: String,
    }

    pub fn handle(payload: &CameraView, _doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let config = cfg.snapshot;
        if payload.view == "fitUv" {
            let mut params = utility_params_value(config).as_object().cloned().unwrap_or_default();
            params.remove(UV_CAMERA_PARAM);
            let fitted = params.get(UV_FIT_PARAM).and_then(serde_json::Value::as_u64).unwrap_or(0);
            params.insert(UV_FIT_PARAM.to_string(), (fitted + 1).into());
            return Ok(Emit::config(vec![LowpolyConfigMutation::SetUtilityParams(SetUtilityParamsEdit { json: serde_json::Value::Object(params).to_string() })]));
        }
        let projection = match payload.view.as_str() {
            "perspective" | "orthographic" => Some(payload.view.clone()),
            "toggleProjection" => Some(if param(config, CAMERA_PROJECTION_PARAM) == "orthographic" { "perspective" } else { "orthographic" }.to_string()),
            _ => None,
        };
        if let Some(projection) = projection {
            return Ok(Emit::config(vec![with_param(config, CAMERA_PROJECTION_PARAM, projection)]));
        }
        let position = view_position(&payload.view, config.world_camera_position, config.world_camera_target)
            .ok_or_else(|| LowpolyFaultKind::CameraViewUnknown.fault(format!("unknown view {}", payload.view)))?;
        Ok(Emit::config(vec![
            LowpolyConfigMutation::SetWorldCamera(SetWorldCameraEdit { position, target: config.world_camera_target, fov: config.world_camera_fov }),
            with_param(config, CAMERA_VIEW_PARAM, payload.view.as_str()),
        ]))
    }
}
//#endregion 🔖️CameraView

//#region 🔖️FrameCamera
pub mod frame_camera {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "frame-camera")]
    pub struct FrameCamera {
        pub scope: Option<String>,
    }

    /// 🌐️ The world positions of the selected components or objects, or of every vertex of the scene.
    fn world_points(snapshot: &LowpolySnapshot, config: &LowpolyConfig, ctx: &LowpolyScratch, everything: bool) -> Result<Vec<[f64; 3]>, String> {
        let doc = try_build_doc(snapshot, config, ctx)?;
        let selection = ctx.current_selection();
        let component = !everything && matches!(selection.mode.as_str(), "vertex" | "edge" | "face") && !selection.ids.is_empty();
        let named = ctx.selected_object_ids();
        let mut points = Vec::new();
        for (index, object) in snapshot.objects.iter().enumerate() {
            let chosen = if everything || (!component && named.is_empty()) {
                true
            } else if component {
                ctx.selection_object_id() == Some(object.id.as_str())
            } else {
                named.contains(&object.id)
            };
            let Some(mesh) = doc.mesh_at(index).filter(|_| chosen) else { continue };
            let vertices: Vec<VertexId> = match selection.mode.as_str() {
                "vertex" if component => selection.ids.iter().copied().map(VertexId).collect(),
                "edge" if component => selection.ids.iter().filter_map(|id| mesh.edge_endpoints(EdgeId(*id)).ok()).flat_map(|(a, b)| [a, b]).collect(),
                "face" if component => selection.ids.iter().flat_map(|id| mesh.face_vertex_ids(FaceId(*id)).unwrap_or_default()).collect(),
                _ => (0..mesh.vertex_count() as u32).map(VertexId).collect(),
            };
            let [x, y, z, w] = euler_degrees_to_quaternion(object.transform.rotation);
            for vertex in vertices {
                let Ok(position) = mesh.vertex_position(vertex) else { continue };
                let v: [f64; 3] = std::array::from_fn(|axis| f64::from(position.0[axis] * object.transform.scale[axis]));
                let t = [2.0 * (y * v[2] - z * v[1]), 2.0 * (z * v[0] - x * v[2]), 2.0 * (x * v[1] - y * v[0])];
                let turned = [v[0] + w * t[0] + (y * t[2] - z * t[1]), v[1] + w * t[1] + (z * t[0] - x * t[2]), v[2] + w * t[2] + (x * t[1] - y * t[0])];
                points.push(to_view(std::array::from_fn(|axis| turned[axis] + f64::from(object.transform.position[axis]))));
            }
        }
        Ok(points)
    }

    pub fn handle(payload: &FrameCamera, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let config = cfg.snapshot;
        let refused = |error: String| LowpolyFaultKind::CameraNothingToFrame.fault(error);
        let drawn = semio_s_artifact_lowpoly_lowpoly_view::visible_snapshot(doc.snapshot, config);
        let points = world_points(&drawn, config, ctx, payload.scope.as_deref() == Some("all")).map_err(refused)?;
        let (position, target) = frame_points(&points, config.world_camera_position, config.world_camera_target, config.world_camera_fov).ok_or_else(|| refused("there is nothing to frame".into()))?;
        Ok(Emit::config(vec![LowpolyConfigMutation::SetWorldCamera(SetWorldCameraEdit { position, target, fov: config.world_camera_fov })]))
    }
}
//#endregion 🔖️FrameCamera

//#region 🧪️Tests
//#endregion 🧪️Tests
