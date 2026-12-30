//! 🎥️ Lowpoly play app commands: the live world-3d camera pose (`setCamera`), the standard views and projections
//! (`cameraView`) and framing (`frameCamera`). UV pan, zoom and fit are routed through the addressed window owner.

use semio_s_artifact_lowpoly_lowpoly_config::{LowpolyConfig, LowpolyConfigMutation, ModelCamera};
use semio_s_artifact_lowpoly_lowpoly_view::try_build_doc;
use semio_s_artifact_lowpoly_lowpoly_kit::framing::frame_points;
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

    pub fn handle(_payload: &SetCamera, _doc: &ArtifactView<'_, LowpolySnapshot>, _cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        Err(Fault::from("lowpoly.model.window-required"))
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

    pub fn handle(_payload: &CameraView, _doc: &ArtifactView<'_, LowpolySnapshot>, _cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        Err(Fault::from("lowpoly.model.window-required"))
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

    pub fn framed_pose(payload: &FrameCamera, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &LowpolyScratch, camera: &ModelCamera) -> Result<([f64; 3], [f64; 3]), Fault> {
        let refused = |error: String| LowpolyFaultKind::CameraNothingToFrame.fault(error);
        let drawn = semio_s_artifact_lowpoly_lowpoly_view::visible_snapshot(doc.snapshot, cfg.snapshot);
        let points = world_points(&drawn, cfg.snapshot, ctx, payload.scope.as_deref() == Some("all")).map_err(refused)?;
        frame_points(&points, camera.position, camera.target, camera.fov).ok_or_else(|| refused("there is nothing to frame".into()))
    }

    pub fn handle(_payload: &FrameCamera, _doc: &ArtifactView<'_, LowpolySnapshot>, _cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        Err(Fault::from("lowpoly.model.window-required"))
    }

}
//#endregion 🔖️FrameCamera

//#region 🧪️Tests
//#endregion 🧪️Tests
