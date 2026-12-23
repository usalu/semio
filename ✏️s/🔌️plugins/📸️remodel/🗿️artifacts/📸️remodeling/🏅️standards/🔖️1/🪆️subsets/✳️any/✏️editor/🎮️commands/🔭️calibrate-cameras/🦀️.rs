//! 🎯️ 🎯️ Remodeling play app commands command — `calibrate-cameras`.

use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::lens_estimates::{lens_estimates, stream_camera_id, StreamLensEstimate};
use semio_s_artifact_remodel_remodeling_mut_calib::standards::v1::subsets::any::schema::mutations::update_camera_calibration::update_camera_calibration;
use semio_s_artifact_remodel_remodeling_mut_calib::standards::v1::subsets::any::schema::mutations::create_camera_calibration::create_camera_calibration;
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::CameraCalibration;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "calibrate-cameras")]
pub struct CalibrateCameras {}

/// 📏️ Writes what a reconstruction measured into the camera of each estimated stream; a locked camera stays as it is.
pub fn measured_calibrations(scene: &RemodelingSnapshot, estimates: &[StreamLensEstimate]) -> Vec<RemodelingMutation> {
    let mut written: Vec<&str> = Vec::new();
    let mut mutations = Vec::new();
    for estimate in estimates {
        let Some(stream) = scene.streams.iter().find(|stream| stream.id == estimate.stream_id) else { continue };
        let camera_id = stream_camera_id(stream);
        if written.contains(&camera_id) {
            continue;
        }
        written.push(camera_id);
        let held = scene.calibration.cameras.iter().find(|camera| camera.id == camera_id);
        match held {
            Some(camera) if camera.locked => {}
            Some(camera) => {
                let measured = estimate.calibration(camera_id, held);
                if measured != *camera {
                    mutations.push(update_camera_calibration(measured));
                }
            }
            None => mutations.push(create_camera_calibration(estimate.calibration(camera_id, None))),
        }
    }
    mutations
}

/// 🎯️ Writes the lenses the last reconstruction measured (see [`measured_calibrations`]) and estimates default intrinsics, shown to the user as such and not as a calibration: a pinhole with
/// `fx = fy = max(width, height)`, the principal point centred and no distortion, for every camera id a stream
/// references that has neither a measurement nor an entry, one `create-camera-calibration` each. A
/// reconstruction starts from these and refines them unless the user locks the camera.
pub fn handle(_payload: &CalibrateCameras, doc: &ArtifactView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    let scene = doc.snapshot;
    let estimates = lens_estimates(scene);
    let mut mutations = measured_calibrations(scene, &estimates);
    let mut seen: Vec<String> = scene.calibration.cameras.iter().map(|camera| camera.id.clone()).collect();
    seen.extend(scene.streams.iter().filter(|stream| estimates.iter().any(|estimate| estimate.stream_id == stream.id)).map(|stream| stream_camera_id(stream).to_string()));
    for stream in &scene.streams {
        let Some(camera_id) = &stream.camera_id else { continue };
        if seen.iter().any(|id| id == camera_id) {
            continue;
        }
        let Some(frame) = stream.frames.first() else { continue };
        let Some((width, height)) = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::remodeling_asset_dimensions(scene, &frame.asset_id) else { continue };
        let (width, height) = (width.max(1), height.max(1));
        let f = f64::from(width.max(height));
        seen.push(camera_id.clone());
        mutations.push(create_camera_calibration(CameraCalibration {
            id: camera_id.clone(),
            label: camera_id.clone(),
            model: "pinhole".into(),
            fx: f,
            fy: f,
            cx: f64::from(width) / 2.0,
            cy: f64::from(height) / 2.0,
            skew: 0.0,
            distortion: [0.0; 5],
            rms_reprojection_px: None,
            locked: false,
        }));
    }
    Ok(Emit::mutations(mutations))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
