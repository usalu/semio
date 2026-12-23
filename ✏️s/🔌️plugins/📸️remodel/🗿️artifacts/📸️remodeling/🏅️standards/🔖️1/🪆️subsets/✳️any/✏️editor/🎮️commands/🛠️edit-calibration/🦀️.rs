//! 🎯️ 🎯️ Remodeling play app commands command — `edit-calibration`.

use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_remodel_remodeling_mut_calib::standards::v1::subsets::any::schema::mutations::create_camera_calibration::create_camera_calibration;
use semio_s_artifact_remodel_remodeling_mut_calib::standards::v1::subsets::any::schema::mutations::update_camera_calibration::update_camera_calibration;
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::CameraCalibration;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "edit-calibration")]
pub struct EditCalibration {
    pub camera_id: String,
    #[value(default)]
    pub label: Option<String>,
    #[value(default)]
    pub model: Option<String>,
    #[value(default)]
    pub fx: Option<f64>,
    #[value(default)]
    pub fy: Option<f64>,
    #[value(default)]
    pub cx: Option<f64>,
    #[value(default)]
    pub cy: Option<f64>,
    #[value(default)]
    pub skew: Option<f64>,
    #[value(default)]
    pub k1: Option<f32>,
    #[value(default)]
    pub k2: Option<f32>,
    #[value(default)]
    pub k3: Option<f32>,
    #[value(default)]
    pub p1: Option<f32>,
    #[value(default)]
    pub p2: Option<f32>,
    #[value(default)]
    pub locked: Option<bool>,
}

/// 🎚️ Changes exactly the calibration values the payload names; every other value of the camera keeps what it holds.
/// A camera that does not exist yet starts as a pinhole with a focal length of 1000 pixels.
pub fn handle(payload: &EditCalibration, doc: &ArtifactView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    let existing = doc.snapshot.calibration.cameras.iter().find(|camera| camera.id == payload.camera_id);
    let held = existing.cloned().unwrap_or_else(|| CameraCalibration { id: payload.camera_id.clone(), label: String::new(), model: "pinhole".into(), fx: 1000.0, fy: 1000.0, cx: 0.0, cy: 0.0, skew: 0.0, distortion: [0.0; 5], rms_reprojection_px: None, locked: false });
    let [k1, k2, k3, p1, p2] = held.distortion;
    let mut entry = CameraCalibration {
        id: payload.camera_id.clone(),
        label: payload.label.clone().unwrap_or_else(|| held.label.clone()),
        model: payload.model.clone().unwrap_or_else(|| held.model.clone()),
        fx: payload.fx.unwrap_or(held.fx),
        fy: payload.fy.unwrap_or(held.fy),
        cx: payload.cx.unwrap_or(held.cx),
        cy: payload.cy.unwrap_or(held.cy),
        skew: payload.skew.unwrap_or(held.skew),
        distortion: [payload.k1.unwrap_or(k1), payload.k2.unwrap_or(k2), payload.k3.unwrap_or(k3), payload.p1.unwrap_or(p1), payload.p2.unwrap_or(p2)],
        rms_reprojection_px: None,
        locked: payload.locked.unwrap_or(held.locked),
    };
    if (entry.fx, entry.fy, entry.cx, entry.cy, entry.skew, entry.distortion, &entry.model) == (held.fx, held.fy, held.cx, held.cy, held.skew, held.distortion, &held.model) {
        entry.rms_reprojection_px = held.rms_reprojection_px;
    }
    let mutation = if existing.is_some() { update_camera_calibration(entry) } else { create_camera_calibration(entry) };
    Ok(Emit::mutations(vec![mutation]))
}

//#region 🧪️Tests
//#endregion 🧪️Tests
