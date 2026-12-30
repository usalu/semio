//! 🎚️ Persisted navigation for one exact Lowpoly UV window.

use protocol::{ColdMutation as _, ColdMutationDiff as _, ColdDiffAlgebra as _};
use semio_framework_value_derive::{FromValue, ToValue};

use crate::window_config::lowpoly_window_config;

lowpoly_window_config! {
    state: LowpolyUvWindowConfig, patch: LowpolyUvWindowPatch, mutation: LowpolyUvWindowMutation, owner: LowpolyUvWindowOwner, kind: LOWPOLY_UV_KIND,
    artifact_id: "s.lowpoly.lowpoly.uvwindowconfig", extension: "lowpolyuvwindowcfg", schema: "lowpoly.uv-window-config",
    descriptor_owner: "lowpoly/editor/paint/uv/config", display_name: "Set Lowpoly UV Window Configuration", payload_bytes: |patch: &LowpolyUvWindowPatch| patch.model_source.as_ref().map_or(0, String::len),
    fields: { camera_x: f64 = 0.0, camera_y: f64 = 0.0, zoom: f64 = 1.0, has_camera: bool = false, fit_revision: u32 = 0, checker: bool = false, stretch: bool = false, pixel_snap: bool = false, select_island: bool = false, scale_axes: bool = false, move_u: f64 = 0.0, move_v: f64 = 0.0, angle: f64 = 0.0, scale_u: f64 = 1.0, scale_v: f64 = 1.0, model_source: String = String::new() }
}

impl LowpolyUvWindowConfig {
    pub fn settings(&self) -> semio_s_artifact_lowpoly_lowpoly_kit::uv_settings::UvSettings {
        semio_s_artifact_lowpoly_lowpoly_kit::uv_settings::UvSettings { checker: self.checker, stretch: self.stretch, pixel_snap: self.pixel_snap, select_island: self.select_island, scale_axes: self.scale_axes, move_u: self.move_u, move_v: self.move_v, angle: self.angle, scale_u: self.scale_u, scale_v: self.scale_v, model_source: self.model_source.clone() }
    }
}

pub const LOWPOLY_UV_KIND: &str = semio_s_artifact_lowpoly_lowpoly_modes::editor::lowpoly::modes::paint::windows::uv::LOWPOLY_PLAY_WINDOW_UV;

pub fn current(snapshot: Option<&semio_plugin::WindowConfigSnapshot>) -> LowpolyUvWindowConfig {
    snapshot.and_then(|snapshot| snapshot.get::<LowpolyUvWindowOwner>()).cloned().unwrap_or_default()
}

pub fn addressed(view: &semio_plugin::ViewModel, patch: LowpolyUvWindowPatch) -> Result<semio_plugin::WindowConfigMutation, semio_plugin::Fault> {
    let id = view.window_id.as_deref().ok_or_else(|| semio_plugin::Fault::from("lowpoly.uv.window-required"))?;
    if !view.window_instances.iter().any(|window| window.id == id && window.window_kind_id == LOWPOLY_UV_KIND) { return Err(semio_plugin::Fault::from("lowpoly.uv.window-kind-required")); }
    Ok(semio_plugin::WindowConfigMutation::of::<LowpolyUvWindowOwner>(id, LowpolyUvWindowMutation::Update { patch }))
}


pub fn window_emit(command: &crate::LowpolyCommand, view: Option<&semio_plugin::ViewModel>, snapshot: Option<&semio_plugin::WindowConfigSnapshot>) -> Option<Result<semio_plugin::Emit<semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation, semio_s_artifact_lowpoly_lowpoly_config::LowpolyConfigMutation>, semio_plugin::Fault>> {
    let mut patch = LowpolyUvWindowPatch::default();
    match command {
        crate::LowpolyCommand::SetCamera(payload) if payload.plane.is_some() => {
            let plane = payload.plane.unwrap();
            if !plane.iter().all(|value| value.is_finite()) || plane[2] <= 0.0 { return Some(Err(semio_plugin::Fault::from("lowpoly.camera.plane-invalid"))); }
            patch.camera_x = Some(plane[0]);
            patch.camera_y = Some(plane[1]);
            patch.zoom = Some(plane[2]);
            patch.has_camera = Some(true);
        }
        crate::LowpolyCommand::SetUtilityParam(payload) if matches!(payload.key.as_str(), "uvChecker" | "uvStretch" | "uvPixelSnap" | "uvSelectIsland" | "uvScaleAxes" | "uvMoveU" | "uvMoveV" | "uvAngle" | "uvScaleU" | "uvScaleV" | "uvModelWindowId") => {
            let Ok(value) = serde_json::from_str::<serde_json::Value>(&payload.value_json) else { return Some(Err(semio_plugin::Fault::from("lowpoly.uv.parameter-invalid"))); };
            let number = || value.as_f64().filter(|value| value.is_finite());
            match payload.key.as_str() {
                "uvChecker" => patch.checker = value.as_bool(),
                "uvStretch" => patch.stretch = value.as_bool(),
                "uvPixelSnap" => patch.pixel_snap = value.as_bool(),
                "uvSelectIsland" => patch.select_island = value.as_bool(),
                "uvScaleAxes" => patch.scale_axes = value.as_bool(),
                "uvMoveU" => patch.move_u = number(),
                "uvMoveV" => patch.move_v = number(),
                "uvAngle" => patch.angle = number(),
                "uvScaleU" => patch.scale_u = number().filter(|value| *value > 0.0),
                "uvScaleV" => patch.scale_v = number().filter(|value| *value > 0.0),
                "uvModelWindowId" => {
                    let Some(id) = value.as_str() else { return Some(Err(semio_plugin::Fault::from("lowpoly.uv.parameter-invalid"))); };
                    if !id.is_empty() && !view.is_some_and(|view| view.window_instances.iter().any(|window| window.id == id && window.window_kind_id == crate::model_window_config::LOWPOLY_MODEL_KIND)) {
                        return Some(Err(semio_plugin::Fault::from("lowpoly.model.source-invalid")));
                    }
                    patch.model_source = Some(id.to_string());
                }
                _ => unreachable!(),
            }
            if protocol::DiffAlgebra::<LowpolyUvWindowConfig>::is_empty(&patch) { return Some(Err(semio_plugin::Fault::from("lowpoly.uv.parameter-invalid"))); }
        }
        crate::LowpolyCommand::CameraView(payload) if payload.view == "fitUv" => {
            patch.has_camera = Some(false);
            patch.fit_revision = Some(current(snapshot).fit_revision.wrapping_add(1));
        }
        _ => return None,
    }
    Some((|| {
        let view = view.ok_or_else(|| semio_plugin::Fault::from("lowpoly.uv.window-required"))?;
        Ok(semio_plugin::Emit { window_config_mutations: vec![addressed(view, patch)?], ..Default::default() })
    })())
}


pub fn resolve_transform(payload: &semio_s_artifact_lowpoly_lowpoly_commands::uv::transform_uv::TransformUv, view: Option<&semio_plugin::ViewModel>, snapshot: Option<&semio_plugin::WindowConfigSnapshot>) -> Result<(semio_s_artifact_lowpoly_lowpoly_commands::uv::transform_uv::TransformUv, Option<semio_plugin::WindowConfigMutation>), semio_plugin::Fault> {
    if payload.translate_u.is_some() || payload.translate_v.is_some() || payload.angle.is_some() || payload.scale_u.is_some() || payload.scale_v.is_some() || payload.mirror.is_some() { return Ok((payload.clone(), None)); }
    let pending = semio_s_artifact_lowpoly_lowpoly_commands::uv::transform_uv::pending(&current(snapshot).settings()).ok_or_else(|| semio_plugin::Fault::from("lowpoly.uv.nothing-to-transform"))?;
    let view = view.ok_or_else(|| semio_plugin::Fault::from("lowpoly.uv.window-required"))?;
    let patch = LowpolyUvWindowPatch { move_u: Some(0.0), move_v: Some(0.0), angle: Some(0.0), scale_u: Some(1.0), scale_v: Some(1.0), ..Default::default() };
    Ok((pending, Some(addressed(view, patch)?)))
}
