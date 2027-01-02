//! 🎥️ Shooting viewer — the Scene window: a read-only world-3d view of the shot contributors.
//! Orbit, zoom and pan are the host's own: a viewer publishes no camera.

use crate::standards::v1::subsets::any::io::text::snapshot::{shooting_asset_mesh_id, shooting_environment_json, shooting_frame_json, shooting_model_framing_revision, shooting_scene_camera_json, shooting_shot_assets, ShootingShotModel};
use crate::{shooting_asset_scale, ShootingAsset, ShootingCamera, ShootingShot, ShootingSnapshot};
use semio_framework_pack_json::json;
use semio_framework_pack_json::Value;
use semio_plugin::world3d_scene;
use semio_plugin::world3d_selection_json;
use semio_plugin::{World3dModellingOptions, World3dSection, World3dTone};
use semio_ui_locale::LocalizedLabel;
use std::collections::HashSet;
use semio_plugin::SurfaceKind;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;
use semio_plugin::World3dScene;
use semio_plugin::WorldSunConfig;

fn vec3(v: [f64; 3]) -> Value {
    Value::from(v.iter().map(|c| Value::from(*c)).collect::<Vec<Value>>())
}

fn vec4(v: [f64; 4]) -> Value {
    Value::from(v.iter().map(|c| Value::from(*c)).collect::<Vec<Value>>())
}

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = "shooting-view-scene";
pub const BODY_KEY: &str = "shooting.view.scene";
const SURFACE_ID: &str = "shooting.view.scene3d/scene";
const SHOOTING_VIEW_FALLBACK_MESH_KIND: &str = "box";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the viewer manifest by `crate::viewer::shooting::create_shooting_viewer`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW_KIND_ID.into(),
        label: LocalizedLabel::native("Scene", "Szene"),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::World3d,
        icon_id: "shooting-scene".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: Vec::new(),
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 📦️ The active shot's ordered contributors, or the active asset when there is no shot.
fn shown_models<'a>(snapshot: &'a ShootingSnapshot, shot: Option<&'a ShootingShot>) -> Vec<ShootingShotModel<'a>> {
    match shot {
        Some(shot) => shooting_shot_assets(snapshot, shot).unwrap_or_default(),
        None => crate::active_asset(snapshot).into_iter().map(|asset| ShootingShotModel { asset, opacity: None, role: None }).collect(),
    }
}

fn world_instances_json(models: &[ShootingShotModel<'_>]) -> String {
    let instances: Vec<Value> = models.iter().map(|model| {
        let asset = model.asset;
        json!({
            "id": asset.id.as_str(),
            "meshId": shooting_asset_mesh_id(asset),
            "position": vec3(asset.origin),
            "rotation": vec4(asset.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0])),
            "scale": vec3(shooting_asset_scale(asset)),
            "label": asset.name.as_str(),
            "color": "#6b7280",
            "highlighted": model.role == Some("cutter"),
            "opacity": model.opacity.unwrap_or(if model.role == Some("cutter") { 0.35 } else { 1.0 }),
            "selected": false,
            "hovered": false,
        })
    }).collect();
    Value::from(instances).to_string()
}

fn world_meshes_json(models: &[ShootingShotModel<'_>]) -> String {
    let mut meshes = vec![json!({"id": SHOOTING_VIEW_FALLBACK_MESH_KIND, "kind": SHOOTING_VIEW_FALLBACK_MESH_KIND})];
    let mut seen = HashSet::new();
    for model in models {
        let asset = model.asset;
        let id = shooting_asset_mesh_id(asset);
        if !asset.url.is_empty() && seen.insert(id.clone()) {
            meshes.push(json!({"id": id, "url": asset.url.as_str()}));
        }
    }
    Value::from(meshes).to_string()
}

pub(crate) fn section_options(shot: &ShootingShot) -> Option<World3dModellingOptions> {
    let section = shot.section.as_ref()?;
    Some(World3dModellingOptions { section: Some(World3dSection::new(section.origin, section.normal).capped(World3dTone::Neutral).capped_color(section.world3d_fill().as_deref())), ..Default::default() })
}

/// 👁️ The shot contributors under the document's lighting, with its outline and section plane.
pub fn render(snapshot: &ShootingSnapshot, shot: Option<&ShootingShot>, locale: semio_plugin::Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let models = shown_models(snapshot, shot);
    let revision = if shot.is_some_and(|shot| shot.sources.is_some()) {
        models.iter().flat_map(|model| model.asset.id.bytes().chain([0]).chain(model.asset.url.bytes()).chain([0])).fold(0x811c_9dc5_u32, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193))
    } else { shooting_model_framing_revision(snapshot) };
    semio_plugin::scene_surface(
        SURFACE_ID,
        semio_ui_contract::SurfaceKind::World3d,
        &World3dScene {
            environment_json: Some(shooting_environment_json(snapshot)),
            frame_json: shot.map(shooting_frame_json),
            fit_json: Some(json!({ "enabled": true, "revision": revision, "padding": 1.25 }).to_string()),
            modelling_options: shot.and_then(section_options),
            ..world3d_scene(shooting_scene_camera_json(&ShootingCamera::default()), world_meshes_json(&models), world_instances_json(&models), world3d_selection_json("pick", &[], None), &WorldSunConfig::default())
        },
        semio_plugin::surface_name(locale, "Scene", "Szene"),
        None,
    )
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
