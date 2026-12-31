//! 🖼️ Remodeling play app commands — `toggle-photo` and `remove-photo`: leave a picture out of the next run, take it back
//! in, or remove it from its stream.

use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin, NoConfig, NoConfigMutation};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{excluded_photos, CameraPose, FramePrior, ImageAsset, RemodelingSnapshot, EXCLUDED_PHOTOS_ASSET_ID, EXCLUDED_PHOTOS_MIME};
use semio_s_artifact_remodel_remodeling_mut_calib::standards::v1::subsets::any::schema::mutations::set_frame_prior::set_frame_prior;
use semio_s_artifact_remodel_remodeling_mut_media::standards::v1::subsets::any::schema::mutations::create_asset::create_asset;
use semio_s_artifact_remodel_remodeling_mut_media::standards::v1::subsets::any::schema::mutations::delete_asset::delete_asset;
use semio_s_artifact_remodel_remodeling_mut_media::standards::v1::subsets::any::schema::mutations::remove_stream_frame::remove_stream_frame;
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use semio_framework_value_derive::{FromValue, ToValue};
use std::collections::BTreeSet;

type Outcome = Result<Emit<RemodelingMutation, NoConfigMutation>, Fault>;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "toggle-photo")]
pub struct TogglePhoto {
    pub stream_id: String,
    pub asset_id: String,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "remove-photo")]
pub struct RemovePhoto {
    pub stream_id: String,
    pub asset_id: String,
}

/// 📍️ The frame index of the named picture.
fn frame_of(scene: &RemodelingSnapshot, stream_id: &str, asset_id: &str) -> Result<u32, Fault> {
    scene.streams.iter().find(|stream| stream.id == stream_id).and_then(|stream| stream.frames.iter().find(|frame| frame.asset_id == asset_id)).map(|frame| frame.index).ok_or_else(|| Fault::new(FaultOrigin::App, FaultCode::new("remodeling.photo.unknown"), "there is no such picture".to_string()))
}

/// 📝️ The one edit that stores `excluded`.
fn stored(excluded: &BTreeSet<String>) -> RemodelingMutation {
    if excluded.is_empty() {
        return delete_asset(EXCLUDED_PHOTOS_ASSET_ID.to_string());
    }
    let text = excluded.iter().map(String::as_str).collect::<Vec<_>>().join("\n");
    create_asset(EXCLUDED_PHOTOS_ASSET_ID.to_string(), ImageAsset { mime: EXCLUDED_PHOTOS_MIME.into(), data: base64_codec::base64_standard_encode(text.as_bytes()).into(), width: 0, height: 0 })
}

pub mod toggle_photo {
    use super::*;
    pub use super::TogglePhoto;

    pub fn handle(payload: &TogglePhoto, doc: &ArtifactView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Outcome {
        frame_of(doc.snapshot, &payload.stream_id, &payload.asset_id)?;
        let mut excluded = excluded_photos(doc.snapshot);
        if !excluded.remove(&payload.asset_id) {
            excluded.insert(payload.asset_id.clone());
        }
        Ok(Emit::mutations(vec![stored(&excluded)]))
    }
}

pub mod remove_photo {
    use super::*;
    pub use super::RemovePhoto;

    pub fn handle(payload: &RemovePhoto, doc: &ArtifactView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Outcome {
        let index = frame_of(doc.snapshot, &payload.stream_id, &payload.asset_id)?;
        let mut mutations = vec![remove_stream_frame(payload.stream_id.clone(), index)];
        let mut excluded = excluded_photos(doc.snapshot);
        if excluded.remove(&payload.asset_id) {
            mutations.push(stored(&excluded));
        }
        Ok(Emit::mutations(mutations))
    }
}

/// 🎯️ One coordinate of a frame's position constraint for the next reconstruction.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "set-camera-position")]
pub struct SetCameraPosition {
    pub stream_id: String,
    pub asset_id: String,
    pub axis: String,
    pub value: f64,
}

fn set_position(prior: &mut FramePrior, axis: &str, value: f64) -> Result<(), Fault> {
    let index = match axis { "x" => 0, "y" => 1, "z" => 2, _ => return Err(Fault::new(FaultOrigin::App, FaultCode::new("remodeling.camera.axis"), "unknown position axis".to_string())) };
    if !value.is_finite() { return Err(Fault::new(FaultOrigin::App, FaultCode::new("remodeling.camera.position"), "position must be finite".to_string())); }
    let pose = prior.pose.as_mut().ok_or_else(|| Fault::new(FaultOrigin::App, FaultCode::new("remodeling.camera.unplaced"), "the camera has no estimated position".to_string()))?;
    pose.position[index] = value;
    pose.position_fixed = true;
    Ok(())
}

pub mod set_camera_position {
    use super::*;
    pub use super::SetCameraPosition;
    pub fn handle(payload: &SetCameraPosition, doc: &ArtifactView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Outcome {
        let scene = doc.snapshot;
        let index = frame_of(scene, &payload.stream_id, &payload.asset_id)?;
        let mut prior = scene.frame_priors.iter().find(|prior| prior.asset_id == payload.asset_id).cloned().unwrap_or_else(|| FramePrior { asset_id: payload.asset_id.clone(), ..Default::default() });
        if prior.pose.is_none() {
            prior.pose = scene.reconstructed_camera_for(&payload.stream_id, index).map(|pose| CameraPose { position: pose.translation.map(f64::from), ..Default::default() });
        }
        set_position(&mut prior, &payload.axis, payload.value)?;
        Ok(Emit::mutations(vec![set_frame_prior(prior)]))
    }
}


#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "set-camera-pose-mode")]
pub struct SetCameraPoseMode {
    pub stream_id: String,
    pub asset_id: String,
    pub mode: String,
}

fn apply_pose_mode(prior: &mut FramePrior, mode: &str) -> Result<(), Fault> {
    match mode {
        "initialize" if prior.pose.is_none() => prior.pose = Some(CameraPose { position: [0.0; 3], position_fixed: true, ..Default::default() }),
        "clear" if prior.pose.is_some() => prior.pose = None,
        _ => return Err(Fault::new(FaultOrigin::App, FaultCode::new("remodeling.camera.pose-mode"), "camera pose action is not available".to_string())),
    }
    Ok(())
}

pub mod set_camera_pose_mode {
    use super::*;
    pub use super::SetCameraPoseMode;

    pub fn handle(payload: &SetCameraPoseMode, doc: &ArtifactView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Outcome {
        let scene = doc.snapshot;
        let index = frame_of(scene, &payload.stream_id, &payload.asset_id)?;
        let mut prior = scene.frame_priors.iter().find(|prior| prior.asset_id == payload.asset_id).cloned().unwrap_or_else(|| FramePrior { asset_id: payload.asset_id.clone(), ..Default::default() });
        if payload.mode == "initialize" && scene.reconstructed_camera_for(&payload.stream_id, index).is_some() {
            return Err(Fault::new(FaultOrigin::App, FaultCode::new("remodeling.camera.placed"), "the camera already has an estimated position".to_string()));
        }
        apply_pose_mode(&mut prior, &payload.mode)?;
        Ok(Emit::mutations(vec![set_frame_prior(prior)]))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod position_tests;
