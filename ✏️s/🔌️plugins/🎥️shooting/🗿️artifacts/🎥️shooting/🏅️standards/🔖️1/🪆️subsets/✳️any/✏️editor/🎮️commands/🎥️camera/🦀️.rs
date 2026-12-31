//! 🎥️ Shooting play app commands — the saved-camera catalogue, the free/live viewport camera and the standard views.
//!
//! `SetCamera`/`LoadSavedCamera` are config-only: the free/live viewport camera is session-only runtime state, never a
//! document field (see `ShootingConfig::camera`). `SetShotCamera` and `SaveCamera` ARE real document mutations; the
//! label `SaveCamera` stores is the text the scene window's camera field submits — typing it publishes nothing.

use crate::editor::shooting::config::{SetCamera as SetConfigCamera, SetCenterModel as SetConfigCenterModel, SetFitRevision, ShootingConfig, ShootingConfigMutation};
use crate::editor::shooting::ui_helpers_and_io::{scene_is_framed, ShootingDispatchCtx, CAMERA_POSED};
use crate::mutations::create_saved_camera::CreateSavedCamera;
use crate::mutations::patch_shot_camera::PatchShotCamera;
use crate::mutations::replace_shot_camera::ReplaceShotCamera;
use crate::mutations::set_shot_auto_fit::SetShotAutoFit;
use crate::standards::v1::subsets::any::schema::mutations::ShootingMutation;
use crate::{ShootingCamera, ShootingSavedCamera, ShootingShot, ShootingSnapshot};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️StandardViews
/// 🧭️ The standard views of the Z-up world every model is mounted in: name, unit direction from the target to the eye, screen up.
pub const STANDARD_VIEWS: [(&str, [f64; 3], [f64; 3]); 7] = [
    ("top", [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
    ("bottom", [0.0, 0.0, -1.0], [0.0, -1.0, 0.0]),
    ("front", [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]),
    ("back", [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
    ("left", [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
    ("right", [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
    ("isometric", [0.577_350_269_189_625_8, -0.577_350_269_189_625_8, 0.577_350_269_189_625_8], [0.0, 0.0, 1.0]),
];

const STANDARD_VIEW_DISTANCE: f64 = 10.0;

/// 🫥️ The value of a view select while nothing is chosen.
const UNCHOSEN_VIEW: &str = "custom";

/// 📐️ `current` turned to `view`: a standard view is parallel and keeps target and eye distance; `perspective` only switches the projection back.
pub fn standard_view_camera(view: &str, current: &ShootingCamera) -> Option<ShootingCamera> {
    if view == "perspective" {
        return Some(ShootingCamera { projection: Some("perspective".into()), zoom: 1.0, ..current.clone() });
    }
    let (_, direction, up) = STANDARD_VIEWS.into_iter().find(|(name, _, _)| *name == view)?;
    let length = (0..3).map(|axis| (current.position[axis] - current.target[axis]).powi(2)).sum::<f64>().sqrt();
    let distance = if length.is_finite() && length > 1.0e-6 { length } else { STANDARD_VIEW_DISTANCE };
    Some(ShootingCamera { position: std::array::from_fn(|axis| current.target[axis] + direction[axis] * distance), up: Some(up), projection: Some("orthographic".into()), zoom: 1.0, ..current.clone() })
}

fn view_camera(view: &str, current: &ShootingCamera) -> Result<ShootingCamera, Fault> {
    standard_view_camera(view, current).ok_or_else(|| Fault::new(FaultOrigin::App, FaultCode::new("shooting.view.unknown"), format!("'{view}' is not a standard view")).with_param("view", view.to_owned()))
}

pub use crate::editor::shooting::ui_helpers_and_io::target_shots;

/// ✍️ Gives each target shot the camera and framing `next` derives from its current one. A shot that shares a saved
/// camera with another shot first gets a slot of its own, so no untargeted shot moves.
pub fn write_shot_cameras(snapshot: &ShootingSnapshot, targets: &[&ShootingShot], fallback: &ShootingCamera, next: impl Fn(&ShootingShot, &ShootingCamera) -> (ShootingCamera, bool)) -> Vec<ShootingMutation> {
    let mut mutations = Vec::new();
    for shot in targets {
        let current = crate::shooting_resolve_shot_camera(snapshot, shot, fallback);
        let (camera, auto_fit) = next(shot, &current);
        let linked = shot.camera_id.as_ref().filter(|id| snapshot.saved_cameras.iter().any(|entry| &entry.id == *id));
        if linked.is_none() || camera != current {
            let slot = format!("shot-camera:{}", shot.id);
            let shared = linked.is_none_or(|id| snapshot.shots.iter().any(|other| other.id != shot.id && other.camera_id.as_ref() == Some(id)));
            if shared && !snapshot.saved_cameras.iter().any(|entry| entry.id == slot) {
                mutations.push(ShootingMutation::PatchShotCamera(PatchShotCamera { shot_id: shot.id.clone(), field: "projection".into(), camera: camera.clone(), fallback: camera.clone(), release: None }));
            }
            if linked.is_some() {
                mutations.push(ShootingMutation::ReplaceShotCamera(ReplaceShotCamera { shot_id: shot.id.clone(), new_camera: camera }));
            }
        }
        if shot.auto_fit != Some(auto_fit) {
            mutations.push(ShootingMutation::SetShotAutoFit(SetShotAutoFit { id: shot.id.clone(), auto_fit: Some(auto_fit) }));
        }
    }
    mutations
}

/// 🔍️ What the scene camera's zoom is multiplied by to give the zoom at which `shot` draws exactly its frame over the
/// scene, the largest box of the shot's aspect the `viewport` holds: output pixels per frame pixel for a parallel view,
/// the view height over the frame height for a perspective eye. `None` while no host has reported its viewport.
///
/// @see `worldShotZoomFactorV1`, its React twin.
pub fn shot_zoom_factor(camera: &ShootingCamera, viewport: &[f64], shot: &ShootingShot) -> Option<f64> {
    let &[width, height] = viewport else { return None };
    let (sheet_width, sheet_height) = (f64::from(shot.width), f64::from(shot.height));
    let share = (width / sheet_width).min(height / sheet_height);
    let factor = if camera.projection.as_deref() == Some("orthographic") { share.recip() } else { height / (sheet_height * share) };
    (factor.is_finite() && factor > 0.0).then_some(factor)
}

/// 🔭️ Config edits that put the scene camera on `camera`, framing the model when `center_model` asks for it. The new
/// camera alone makes the scene window frame anew: a changed `fit_revision` in the same turn would let the host frame
/// the previous camera first.
fn scene_camera_edits(cfg: &ShootingConfig, camera: ShootingCamera, center_model: bool) -> Vec<ShootingConfigMutation> {
    vec![
        ShootingConfigMutation::SetCamera(SetConfigCamera { camera }),
        ShootingConfigMutation::SetCenterModel(SetConfigCenterModel { value: center_model }),
        ShootingConfigMutation::SetFitRevision(SetFitRevision { value: cfg.fit_revision & !CAMERA_POSED }),
    ]
}
//#endregion 🔖️StandardViews

//#region 🔖️SetStandardView
pub mod set_standard_view {
    use super::*;

    /// 🧭️ Turns the scene camera to a standard view and frames the model.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "standard-view")]
    pub struct SetStandardView {
        pub view: String,
    }

    pub fn handle(payload: &SetStandardView, _doc: &ArtifactView<'_, ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        if payload.view == UNCHOSEN_VIEW {
            return Ok(Emit::default());
        }
        let camera = view_camera(&payload.view, &cfg.snapshot.camera)?;
        Ok(Emit::config(scene_camera_edits(cfg.snapshot, camera, true)))
    }
}
//#endregion 🔖️SetStandardView

//#region 🔖️SetShotView
pub mod set_shot_view {
    use super::*;

    /// 🗺️ Turns the cameras of the addressed shots to a standard view and fits them to the model.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "shot-view")]
    pub struct SetShotView {
        pub shot_ids: Vec<String>,
        pub view: String,
    }

    pub fn handle(payload: &SetShotView, doc: &ArtifactView<'_, ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        if payload.view == UNCHOSEN_VIEW {
            return Ok(Emit::default());
        }
        view_camera(&payload.view, &cfg.snapshot.camera)?;
        let targets = target_shots(doc.snapshot, &payload.shot_ids, &cfg.snapshot.selected_shot_ids);
        let mutations = write_shot_cameras(doc.snapshot, &targets, &cfg.snapshot.camera, |_, current| (standard_view_camera(&payload.view, current).unwrap_or_else(|| current.clone()), true));
        Ok(Emit::mutations(mutations))
    }
}
//#endregion 🔖️SetShotView

//#region 🔖️UseCurrentView
pub mod use_current_view {
    use super::*;

    /// 📸️ Writes the scene camera to the addressed shots. While the scene shows the fit of the model the shot is fitted
    /// by the same rule; a view the user has posed is taken as the shot's frame over the scene holds it. A parallel view
    /// whose zoom is invalid or viewport unavailable is fitted instead.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "use-current-view")]
    pub struct UseCurrentView {
        pub shot_ids: Vec<String>,
    }

    pub fn handle(payload: &UseCurrentView, doc: &ArtifactView<'_, ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        let targets = target_shots(doc.snapshot, &payload.shot_ids, &cfg.snapshot.selected_shot_ids);
        let scene = &cfg.snapshot.camera;
        let framed = scene_is_framed(cfg.snapshot);
        let parallel = scene.projection.as_deref() == Some("orthographic");
        let mutations = write_shot_cameras(doc.snapshot, &targets, scene, |shot, _| match shot_zoom_factor(scene, &ctx.viewport, shot) {
            Some(factor) if !framed && scene.zoom.is_finite() && scene.zoom > 0.0 => (ShootingCamera { zoom: scene.zoom * factor, ..scene.clone() }, false),
            _ => (scene.clone(), framed || parallel),
        });
        Ok(Emit::mutations(mutations))
    }
}
//#endregion 🔖️UseCurrentView

//#region 🔖️ViewThroughShot
pub mod view_through_shot {
    use super::*;

    /// 👁️ Puts the scene camera where a shot's camera is, framed by the same fit rule its export uses; a shot that is not
    /// fitted shows in its frame over the scene exactly what it draws.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "view-through-shot")]
    pub struct ViewThroughShot {
        pub shot_id: Option<String>,
    }

    pub fn handle(payload: &ViewThroughShot, doc: &ArtifactView<'_, ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        let wanted: Vec<String> = payload.shot_id.iter().filter(|id| !id.is_empty()).cloned().collect();
        let Some(shot) = target_shots(doc.snapshot, &wanted, &cfg.snapshot.selected_shot_ids).first().copied() else { return Ok(Emit::default()) };
        let camera = crate::shooting_resolve_shot_camera(doc.snapshot, shot, &cfg.snapshot.camera);
        let fitted = shot.auto_fit.unwrap_or(cfg.snapshot.center_model);
        let factor = shot_zoom_factor(&camera, &ctx.viewport, shot).filter(|_| !fitted).unwrap_or(1.0);
        Ok(Emit::config(scene_camera_edits(cfg.snapshot, ShootingCamera { zoom: camera.zoom / factor, ..camera }, fitted)))
    }
}
//#endregion 🔖️ViewThroughShot

//#region 🔖️SetShotCamera
pub mod set_shot_camera {
    use super::*;

    /// 🎥️ Deliberately overwrites `shot_id`'s *saved* camera with the given pose — a real, undoable
    /// document edit. A no-op when that shot has no saved camera (the free/live camera is `SetCamera`'s
    /// job, and never reaches this operation).
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "shot-camera")]
    pub struct SetShotCamera {
        pub shot_id: String,
        #[dsl(block)]
        pub camera: ShootingCamera,
    }

    pub fn handle(payload: &SetShotCamera, _doc: &ArtifactView<'_, ShootingSnapshot>, _cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        Ok(Emit::mutations(vec![ShootingMutation::ReplaceShotCamera(ReplaceShotCamera { shot_id: payload.shot_id.clone(), new_camera: payload.camera.clone() })]))
    }
}
//#endregion 🔖️SetShotCamera

//#region 🔖️SaveCamera
pub mod save_camera {
    use super::*;

    /// 💾️ Saves the live viewport camera under `label` (the submitted camera field; `Camera N` when blank).
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "save-camera")]
    pub struct SaveCamera {
        pub label: String,
    }

    pub fn handle(payload: &SaveCamera, doc: &ArtifactView<'_, ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        let snapshot = doc.snapshot;
        let typed = payload.label.trim();
        let label = if typed.is_empty() { format!("Camera {}", snapshot.saved_cameras.len() + 1) } else { typed.to_string() };
        let id = doc.operation()?.entity_id("camera", "saved-view")?;
        let saved_camera = ShootingSavedCamera { id, label, camera: cfg.snapshot.camera.clone() };
        Ok(Emit::mutations(vec![ShootingMutation::CreateSavedCamera(CreateSavedCamera { saved_camera, index: Some(snapshot.saved_cameras.len()) })]))
    }
}
//#endregion 🔖️SaveCamera

//#region 🔖️LoadSavedCamera
pub mod load_saved_camera {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "load-saved-camera")]
    pub struct LoadSavedCamera {
        pub id: String,
    }

    pub fn handle(payload: &LoadSavedCamera, doc: &ArtifactView<'_, ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        match doc.snapshot.saved_cameras.iter().find(|entry| entry.id == payload.id) {
            Some(saved) => {
                let mut edits = vec![ShootingConfigMutation::SetCamera(crate::editor::shooting::config::SetCamera { camera: saved.camera.clone() })];
                if cfg.snapshot.fit_revision & CAMERA_POSED != 0 {
                    edits.push(ShootingConfigMutation::SetFitRevision(SetFitRevision { value: cfg.snapshot.fit_revision & !CAMERA_POSED }));
                }
                Ok(Emit::config(edits))
            }
            None => Ok(Emit::default()),
        }
    }
}
//#endregion 🔖️LoadSavedCamera

//#region 🔖️SetCamera
pub mod set_camera {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
    #[dsl(keyword = "camera")]
    pub struct SetCamera {
        #[dsl(block)]
        pub camera: ShootingCamera,
        /// 🔲️ Width and height of the scene viewport the pose is seen in, empty when the host does not say.
        #[value(default)]
        pub viewport: Vec<f64>,
        /// 📏️ Only the viewport changed: the camera stays as it is.
        #[value(default)]
        pub resized: bool,
        /// 🔄️ A host synchronization updates the camera without declaring a user pose.
        #[value(default)]
        pub synchronized: bool,
    }

    /// 🎥️ A viewport gesture carries no projection, so the current one is kept, and marks the camera as posed by the
    /// user. ONE config edit per dispatch: both World3d hosts dispatch `setCamera` once, when a navigation gesture
    /// settles (React debounced at its end, wgpu on camera settle), so a camera orbit is one edit, never one per
    /// pointer move (design §20.1: no amend on any lane).
    pub fn handle(payload: &SetCamera, _doc: &ArtifactView<'_, ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        if payload.resized {
            return Ok(Emit::default());
        }
        let camera = ShootingCamera { projection: payload.camera.projection.clone().or_else(|| cfg.snapshot.camera.projection.clone()), ..payload.camera.clone() };
        let mut edits = vec![ShootingConfigMutation::SetCamera(crate::editor::shooting::config::SetCamera { camera })];
        if !payload.synchronized && cfg.snapshot.fit_revision & CAMERA_POSED == 0 {
            edits.push(ShootingConfigMutation::SetFitRevision(SetFitRevision { value: cfg.snapshot.fit_revision | CAMERA_POSED }));
        }
        Ok(Emit::config(edits))
    }
}
//#endregion 🔖️SetCamera

//#region 🧪️Tests

//#endregion 🧪️Tests
