//! 🎥️ Persisted camera of one exact Lowpoly model window.

use crate::window_config::lowpoly_window_config;
use protocol::{ColdMutation as _, ColdMutationDiff as _, ColdDiffAlgebra as _};
use semio_framework_value_derive::{FromValue, ToValue};

lowpoly_window_config! {
    state: LowpolyModelWindowConfig, patch: LowpolyModelWindowPatch, mutation: LowpolyModelWindowMutation, owner: LowpolyModelWindowOwner, kind: LOWPOLY_MODEL_KIND,
    artifact_id: "s.lowpoly.lowpoly.modelwindowconfig", extension: "lowpolymodelwindowcfg", schema: "lowpoly.model-window-config",
    descriptor_owner: "lowpoly/editor/edit/model/config", display_name: "Set Lowpoly Model Window Configuration", payload_bytes: |patch: &LowpolyModelWindowPatch| patch.view.as_ref().map_or(0, String::len) + patch.projection.as_ref().map_or(0, String::len),
    fields: {
        #[dsl(coord)] position: [f64; 3] = [18.0, -18.0, 12.0],
        #[dsl(coord)] target: [f64; 3] = [0.0, 0.0, 0.0],
        fov: f64 = 45.0,
        view: String = String::new(),
        projection: String = String::new(),
    }
}

impl LowpolyModelWindowConfig {
    pub fn camera(&self) -> semio_s_artifact_lowpoly_lowpoly_config::ModelCamera {
        semio_s_artifact_lowpoly_lowpoly_config::ModelCamera { position: self.position, target: self.target, fov: self.fov, view: self.view.clone(), projection: self.projection.clone() }
    }
}

pub const LOWPOLY_MODEL_KIND: &str = semio_s_artifact_lowpoly_lowpoly_modes::windows::model::LOWPOLY_PLAY_WINDOW_MAIN;

pub fn from_snapshot(snapshot: Option<&semio_plugin::WindowConfigSnapshot>) -> Option<semio_s_artifact_lowpoly_lowpoly_config::ModelCamera> {
    snapshot.and_then(|snapshot| snapshot.get::<LowpolyModelWindowOwner>()).map(LowpolyModelWindowConfig::camera)
}

pub fn current(snapshot: Option<&semio_plugin::WindowConfigSnapshot>) -> LowpolyModelWindowConfig {
    snapshot.and_then(|snapshot| snapshot.get::<LowpolyModelWindowOwner>()).cloned().unwrap_or_default()
}

pub fn addressed(view: &semio_plugin::ViewModel, patch: LowpolyModelWindowPatch) -> Result<semio_plugin::WindowConfigMutation, semio_plugin::Fault> {
    let id = view.window_id.as_deref().ok_or_else(|| semio_plugin::Fault::from("lowpoly.model.window-required"))?;
    if !view.window_instances.iter().any(|window| window.id == id && window.window_kind_id == LOWPOLY_MODEL_KIND) { return Err(semio_plugin::Fault::from("lowpoly.model.window-kind-required")); }
    Ok(semio_plugin::WindowConfigMutation::of::<LowpolyModelWindowOwner>(id, LowpolyModelWindowMutation::Update { patch }))
}


pub fn model_emit(
    command: &crate::LowpolyCommand,
    view: Option<&semio_plugin::ViewModel>,
    snapshot: Option<&semio_plugin::WindowConfigSnapshot>,
    doc: &semio_plugin::ArtifactView<'_, semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot>,
    cfg: &semio_plugin::ConfigView<'_, semio_s_artifact_lowpoly_lowpoly_config::LowpolyConfig>,
    scratch: &semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::session::LowpolyScratch,
) -> Option<Result<semio_plugin::Emit<semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation, semio_s_artifact_lowpoly_lowpoly_config::LowpolyConfigMutation>, semio_plugin::Fault>> {
    use semio_s_artifact_lowpoly_lowpoly_kit::framing::view_position;
    let camera = current(snapshot).camera();
    let mut patch = LowpolyModelWindowPatch::default();
    match command {
        crate::LowpolyCommand::SetCamera(payload) if payload.plane.is_none() => {
            let (Some(position), Some(target), Some(fov)) = (payload.position, payload.target, payload.fov) else { return Some(Err(semio_plugin::Fault::from("lowpoly.camera.pose-incomplete"))); };
            let changed = semio_s_artifact_lowpoly_lowpoly_config::ModelCamera { position, target, fov, ..camera.clone() };
            if !changed.valid() { return Some(Err(semio_plugin::Fault::from("lowpoly.camera.pose-invalid"))); }
            let orbited = view_position(&camera.view, position, target).is_some_and(|expected| (0..3).any(|axis| (expected[axis] - position[axis]).abs() > 1e-3));
            patch.position = Some(position); patch.target = Some(target); patch.fov = Some(fov);
            if orbited { patch.view = Some(String::new()); }
        }
        crate::LowpolyCommand::CameraView(payload) if payload.view != "fitUv" => {
            match payload.view.as_str() {
                "perspective" | "orthographic" => patch.projection = Some(payload.view.clone()),
                "toggleProjection" => patch.projection = Some(if camera.projection == "orthographic" { "perspective" } else { "orthographic" }.to_string()),
                _ => {
                    let Some(position) = view_position(&payload.view, camera.position, camera.target) else { return Some(Err(semio_plugin::Fault::from("lowpoly.camera.view-unknown"))); };
                    patch.position = Some(position); patch.view = Some(payload.view.clone());
                }
            }
        }
        crate::LowpolyCommand::FrameCamera(payload) => {
            let pose = semio_s_artifact_lowpoly_lowpoly_commands::camera::frame_camera::framed_pose(payload, doc, cfg, scratch, &camera);
            let (position, target) = match pose { Ok(pose) => pose, Err(error) => return Some(Err(error)) };
            patch.position = Some(position); patch.target = Some(target);
        }
        _ => return None,
    }
    Some((|| {
        let view = view.ok_or_else(|| semio_plugin::Fault::from("lowpoly.model.window-required"))?;
        Ok(semio_plugin::Emit { window_config_mutations: vec![addressed(view, patch)?], ..Default::default() })
    })())
}


pub fn project_source<'a>(payload: &'a semio_s_artifact_lowpoly_lowpoly_commands::uv::project_uv::ProjectUv, view: Option<&'a semio_plugin::ViewModel>) -> Result<Option<(&'a str, &'static str)>, semio_plugin::Fault> {
    if !matches!(payload.kind.as_deref(), Some("view" | "camera")) { return Ok(None); }
    let view = view.ok_or_else(|| semio_plugin::Fault::from("lowpoly.model.source-required"))?;
    let valid = |id: &str| view.window_instances.iter().find(|window| window.id == id && window.window_kind_id == LOWPOLY_MODEL_KIND);
    if let Some(id) = payload.model_window_id.as_deref() {
        return valid(id).map(|window| Some((window.id.as_str(), LOWPOLY_MODEL_KIND))).ok_or_else(|| semio_plugin::Fault::from("lowpoly.model.source-invalid"));
    }
    if let Some(window) = view.window_id.as_deref().and_then(valid) { return Ok(Some((window.id.as_str(), LOWPOLY_MODEL_KIND))); }
    let mut candidates = view.window_instances.iter().filter(|window| window.window_kind_id == LOWPOLY_MODEL_KIND);
    let Some(window) = candidates.next() else { return Err(semio_plugin::Fault::from("lowpoly.model.source-required")); };
    if candidates.next().is_some() { return Err(semio_plugin::Fault::from("lowpoly.model.source-ambiguous")); }
    Ok(Some((window.id.as_str(), LOWPOLY_MODEL_KIND)))
}


#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_lowpoly_lowpoly_commands::uv::project_uv::ProjectUv;

    #[test]
    fn projection_source_requires_an_exact_model_pane_when_ambiguous() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🪟️model-window/fixture.json")).unwrap();
        let first = fixture["first"]["id"].as_str().unwrap();
        let second = fixture["second"]["id"].as_str().unwrap();
        let view = semio_plugin::ViewModel { window_id: Some("lowpoly-uv".into()), window_instances: vec![semio_plugin::ViewWindowInstance { id: first.into(), window_kind_id: LOWPOLY_MODEL_KIND.into() }, semio_plugin::ViewWindowInstance { id: second.into(), window_kind_id: LOWPOLY_MODEL_KIND.into() }], ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
        let mut payload = ProjectUv { kind: Some("view".into()), model_window_id: None };
        assert!(project_source(&payload, Some(&view)).is_err());
        payload.model_window_id = Some(second.into());
        assert_eq!(project_source(&payload, Some(&view)).unwrap(), Some((second, LOWPOLY_MODEL_KIND)));
        payload.model_window_id = Some("missing".into());
        assert!(project_source(&payload, Some(&view)).is_err());
    }
}
