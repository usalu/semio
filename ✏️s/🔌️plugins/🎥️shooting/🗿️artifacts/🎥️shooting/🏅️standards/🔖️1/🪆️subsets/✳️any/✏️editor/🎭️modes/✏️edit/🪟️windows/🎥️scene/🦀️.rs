//! 🎥️ Shooting play app — the 3D scene window: the editable studio viewport (assets + lighting).

use crate::editor::shooting::config::ShootingConfig;
use crate::editor::shooting::modes::edit::windows::scene::options;
use crate::editor::shooting::ui_helpers_and_io::{gumball_pivot, standard_view_args, CAMERA_POSED, SHOOTING_ASSET_GRANULARITY, SHOOTING_INTERACTION_DOMAIN};
use crate::editor::shooting::terminology::ShootingLabels;
use crate::editor::shooting::transient::{layers_token, ShootingModelLayers, ShootingTransient};
use crate::is_transparent_shooting_background;
use crate::{shooting_asset_scale, ShootingAsset, ShootingShot, ShootingSnapshot};
use semio_framework_pack_json::json;
use semio_framework_pack_json::{parse, Value};
use semio_plugin::world3d_mesh_id_from_url;
use semio_plugin::world3d_scene;
use semio_plugin::world3d_selection_json;
use semio_plugin::{World3dModellingOptions, World3dSection, World3dTone};
use semio_ui_locale::LocalizedLabel;
use semio_plugin::ContextMenuItemSpec;
use semio_plugin::MeasureSelectItem;
use semio_plugin::Menu;
use semio_plugin::SurfaceKind;
use semio_plugin::WindowEngagement;
use semio_plugin::WindowEngagementInput;
use semio_plugin::WindowEngagementPossible;
use semio_plugin::WindowEngagementStatus;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowMeasure;
use semio_plugin::WindowOptions;
use semio_plugin::World3dScene;
use semio_plugin::WorldSunConfig;
use std::collections::HashSet;

fn vec3(v: [f64; 3]) -> Value {
    Value::from(v.iter().map(|c| Value::from(*c)).collect::<Vec<Value>>())
}

fn vec4(v: [f64; 4]) -> Value {
    Value::from(v.iter().map(|c| Value::from(*c)).collect::<Vec<Value>>())
}

//#region 🔖️Constants
pub const SHOOTING_PLAY_WINDOW_SCENE: &str = "shooting-scene";
pub const SHOOTING_PLAY_BODY_SCENE: &str = "shooting.play.scene";
const SHOOTING_PLAY_SURFACE_SCENE: &str = "shooting.play.scene";
const SHOOTING_FALLBACK_MESH_KIND: &str = "box";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::shooting::create_shooting_app`. `options.measures`
/// stays empty here on purpose: shooting's measures are config-derived and rebuilt per frame by
/// [`window_measures`], not frozen into the manifest.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: SHOOTING_PLAY_WINDOW_SCENE.into(),
        label: LocalizedLabel::native("Scene", "Szene"),
        body_key: SHOOTING_PLAY_BODY_SCENE.into(),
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

/// 🎚️ The live chrome measures for this window, collected from its `☑️options/*` components.
pub fn window_measures(snapshot: &ShootingSnapshot, center_model: bool, labels: &ShootingLabels) -> Vec<WindowMeasure> {
    vec![
        options::center_model::measure(center_model, labels),
        options::sun_enabled::measure(snapshot, labels),
        options::sun_azimuth::measure(snapshot, labels),
        options::sun_elevation::measure(snapshot, labels),
        options::sun_intensity::measure(snapshot, labels),
        options::ambient::measure(snapshot, labels),
        options::shadow::measure(snapshot, labels),
        options::roughness::measure(snapshot, labels),
        view_measures(labels),
    ]
}

/// 🔭️ The views of the scene camera in menu and key order; the last one, perspective, does not apply to shots.
fn scene_views(labels: &ShootingLabels) -> [(&'static str, String); 8] {
    [
        ("top", labels.view_top.into()),
        ("bottom", labels.view_bottom.into()),
        ("front", labels.view_front.into()),
        ("back", labels.view_back.into()),
        ("left", labels.view_left.into()),
        ("right", labels.view_right.into()),
        ("isometric", labels.view_isometric.into()),
        ("perspective", labels.view_perspective.into()),
    ]
}

/// 🖱️ The scene's context menu: import, the camera views alone in their submenu because a longer one folds, the ways between scene and shot, and the active asset.
pub fn context_menu(snapshot: &ShootingSnapshot, labels: &ShootingLabels, menu: Menu<'_>) -> Vec<ContextMenuItemSpec> {
    let row = |id: String, label: String, icon: &str, action: &str, args: Option<semio_plugin::DslValue>| ContextMenuItemSpec { id, label: Some(label), icon: Some(icon.into()), action: Some(action.into()), args, ..Default::default() };
    menu.item(row("importAssetRequest".into(), labels.model_asset.into(), "box", "importAssetRequest", None))
        .submenu("shooting.menu.views", labels.camera_views.as_str(), "camera", |menu| {
            scene_views(labels)
                .into_iter()
                .fold(menu, |menu, (view, label)| menu.item(row(format!("setStandardView.{view}"), label, "camera", "setStandardView", Some(standard_view_args(view)))))
        })
        .item(row("useCurrentView".into(), labels.use_current_view.into(), "camera", "useCurrentView", None))
        .item(row("viewThroughShot".into(), labels.view_through_shot.into(), "focus", "viewThroughShot", None))
        .when(!snapshot.assets.is_empty(), |menu| {
            menu.item(row("replaceAssetRequest".into(), labels.replace_model.into(), "refresh-cw", "replaceAssetRequest", None))
                .item(ContextMenuItemSpec { destructive: Some(true), ..row("deleteAsset".into(), labels.delete_asset.into(), "trash-2", "deleteAsset", None) })
        })
        .build()
}

/// 🧭️ Standard views for the scene camera and the selected shots, and the two ways between them.
fn view_measures(labels: &ShootingLabels) -> WindowMeasure {
    let select = |id: &str, label: String, views: &[(&str, String)], action: &str| WindowMeasure::Select {
        id: id.into(),
        label: Some(label),
        value: "custom".into(),
        items: std::iter::once(&("custom", labels.view_choose.into())).chain(views).map(|(value, label)| MeasureSelectItem { id: format!("{id}.{value}"), value: (*value).into(), label: label.clone() }).collect(),
        on_change: crate::editor::shooting::ui_helpers_and_io::shooting_window_action(action, None),
    };
    let toggle = |id: &str, icon: &str, label: String, action: &str| WindowMeasure::Toggle { id: id.into(), icon_id: icon.into(), label: Some(label), pressed: false, text: None, on_change: crate::editor::shooting::ui_helpers_and_io::shooting_window_action(action, None) };
    let views = scene_views(labels);
    let shot_view = select("shooting.measure.shot-view", labels.shot_view.into(), &views[..views.len() - 1], "setShotView");
    WindowMeasure::measure_group(
        "shooting.measure.views",
        labels.camera_views,
        vec![
            select("shooting.measure.scene-view", labels.scene_view.into(), &views, "setStandardView"),
            shot_view,
            toggle("shooting.measure.use-current-view", "camera", labels.use_current_view.into(), "useCurrentView"),
            toggle("shooting.measure.view-through-shot", "focus", labels.view_through_shot.into(), "viewThroughShot"),
        ],
    )
}

/// 🎥️ The scene window's engagement: the camera field submits its text to `saveCamera` (typing publishes nothing; the
/// host holds the line), the saved cameras are the possibles, and the status counts assets and shots.
pub fn engagement(snapshot: &ShootingSnapshot, labels: &ShootingLabels) -> WindowEngagement {
    WindowEngagement {
        session_active: Some(true),
        options: None,
        input: Some(WindowEngagementInput {
            id: Some("shooting.camera-label".into()),
            value: None,
            placeholder: Some(labels.camera_label_placeholder.into()),
            disabled: None,
            on_change: None,
            on_submit: Some(crate::editor::shooting::ui_helpers_and_io::shooting_window_action("saveCamera", None)),
            on_repeat_last: None,
            on_abort: None,
        }),
        control: None,
        controls: None,
        status: Some(vec![WindowEngagementStatus { id: "shooting.status.model".into(), text: format!("{} assets · {} shots", snapshot.assets.len(), snapshot.shots.len()) }]),
        possible_engagements: Some(
            snapshot
                .saved_cameras
                .iter()
                .map(|saved| WindowEngagementPossible {
                    id: format!("shooting.camera.{}", saved.id),
                    label: saved.label.clone(),
                    detail: Some(labels.load_camera.into()),
                    shortcut: None,
                    action: Some(crate::editor::shooting::ui_helpers_and_io::shooting_window_action("loadSavedCamera", Some(semio_framework_value::DslValue::object([("id".into(), semio_framework_value::DslValue::String(saved.id.clone()))])))),
                })
                .collect(),
        ),
        requested_utility: None,
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// ✂️ The active shot's cut plane as both World3d hosts show it: the removed half clipped and the cut capped.
fn section_options(shot: &ShootingShot) -> Option<World3dModellingOptions> {
    let section = shot.section.as_ref()?;
    Some(World3dModellingOptions { section: Some(World3dSection::new(section.origin, section.normal).capped(World3dTone::Neutral)), ..Default::default() })
}

/// 🎥️ The camera as both World3d hosts read it: a whole projection spec, and `preserveCamera` so no projection pane reframes it.
fn camera_json(camera: &crate::ShootingCamera) -> String {
    let mode = match camera.projection.as_deref() {
        Some("orthographic") => json!({ "kind": "orthographic" }),
        _ => json!({ "kind": "threePoint", "fov": camera.fov }),
    };
    let mut value = json!({
        "position": vec3(camera.position),
        "target": vec3(camera.target),
        "fov": camera.fov,
        "zoom": camera.zoom,
        "projection": { "mode": mode, "orientation": { "type": "free" } },
        "projectionFrame": "preserveCamera",
    });
    if let (Some(object), Some(up)) = (value.as_object_mut(), camera.up) {
        object.insert("up", vec3(up));
    }
    value.to_string()
}

pub fn asset_mesh_id(asset: &ShootingAsset) -> String {
    if asset.url.is_empty() { SHOOTING_FALLBACK_MESH_KIND.into() }
    else if asset.url.starts_with("data:") { format!("mesh:shooting:{}", asset.id) }
    else { world3d_mesh_id_from_url(&asset.url) }
}

/// 👁️ The assets the scene shows: the active one, which the drawing shows, and with it the picked ones. Every other
/// asset is left out, so that the fit of the scene and the drawing frame the same model.
pub fn shown_assets<'a>(snapshot: &'a ShootingSnapshot, selected: &[String]) -> Vec<&'a ShootingAsset> {
    let active = crate::active_asset(snapshot).map(|asset| asset.id.as_str());
    snapshot.assets.iter().filter(|asset| active == Some(asset.id.as_str()) || (selected.contains(&asset.id))).collect()
}

/// 🕹️ Hover is the framework-owned `"assets"` interaction domain's, so `hovered` is always `false`.
fn world_instances_json(snapshot: &ShootingSnapshot, selected: &[String]) -> String {
    let instances: Vec<Value> = shown_assets(snapshot, selected)
        .into_iter()
        .map(|asset| {
            let marked = selected.contains(&asset.id);
            let mesh_id = asset_mesh_id(asset);
            json!({
                "id": asset.id.as_str(),
                "meshId": mesh_id,
                "position": vec3([
                    asset.origin.first().copied().unwrap_or(0.0),
                    asset.origin.get(1).copied().unwrap_or(0.0),
                    asset.origin.get(2).copied().unwrap_or(0.0),
                ]),
                "rotation": vec4(asset.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0])),
                "scale": vec3(shooting_asset_scale(asset)),
                "label": asset.name.as_str(),
                "color": if marked { "#9aa0ab" } else { "#6b7280" },
                "selected": marked,
                "hovered": false,
            })
        })
        .collect();
    Value::from(instances).to_string()
}

/// 🗂️ A model entry carries `layersToken` while the transient does not hold its source layers, which asks the scene host to report them once.
fn world_meshes_json(snapshot: &ShootingSnapshot, selected: &[String], transient: &ShootingTransient) -> String {
    let mut meshes = vec![json!({"id": SHOOTING_FALLBACK_MESH_KIND, "kind": SHOOTING_FALLBACK_MESH_KIND})];
    let mut seen = HashSet::new();
    for asset in shown_assets(snapshot, selected) {
        if asset.url.is_empty() { continue; }
        let id = asset_mesh_id(asset);
        if seen.insert(id.clone()) {
            let mut mesh = json!({"id": id, "url": asset.url.as_str()});
            if transient.model(&asset.url).is_none() {
                if let Some(object) = mesh.as_object_mut() {
                    object.insert("layersToken", json!(layers_token(&asset.url)));
                }
            }
            meshes.push(mesh);
        }
    }
    Value::from(meshes).to_string()
}

/// 🕹️ The transform handles show while assets are picked and a transform utility is active; picks and hover go
/// directly to the `"assets"` domain. The payload answers with the picked ids, which retires the host's own cover over a
/// pick, so that a cleared selection clears and the handles stay where this payload puts them.
pub(crate) fn world_selection_json(snapshot: &ShootingSnapshot, active_utility: &str, selected: &[String], models: &[ShootingModelLayers]) -> String {
    let pivot = gumball_pivot(snapshot, selected, models).filter(|_| matches!(active_utility, "move" | "rotate" | "scale"));
    let picked: Vec<String> = snapshot.assets.iter().map(|asset| asset.id.clone()).filter(|id| selected.contains(id)).collect();
    let mut value: Value = parse(&world3d_selection_json("pick", &picked, None), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or_else(|_| json!({}));
    if let Some(object) = value.as_object_mut() {
        object.insert("transformMode", json!(active_utility));
        object.insert("activeObjectId", json!(snapshot.active_asset_id.as_str()));
        object.insert("gumballActive", json!(pivot.is_some()));
        if let Some(pivot) = pivot {
            object.insert("gumballTarget", vec3(pivot));
        }
    }
    value.to_string()
}

fn shooting_environment_json(snapshot: &ShootingSnapshot) -> String {
    let scene = &snapshot.scene;
    let mut value = json!({
        "ambient": { "intensity": scene.ambient.intensity, "color": scene.ambient.color.as_str() },
        "sun": { "enabled": scene.sun.enabled, "azimuth": scene.sun.azimuth, "elevation": scene.sun.elevation, "intensity": scene.sun.intensity, "color": scene.sun.color.as_str() },
        "shadow": { "enabled": scene.shadow.enabled, "opacity": scene.shadow.opacity, "softness": scene.shadow.softness },
        "material": { "color": scene.material.color.as_str(), "metalness": scene.material.metalness, "roughness": scene.material.roughness, "emissive": scene.material.emissive.as_str(), "emissiveIntensity": scene.material.emissive_intensity, "stroke": scene.material.stroke.as_str() },
    });
    if let Some(object) = value.as_object_mut() {
        if !is_transparent_shooting_background(&scene.background) {
            object.insert("background", json!(scene.background.as_str()));
        }
    }
    value.to_string()
}

fn shooting_frame_json(shot: &ShootingShot) -> String {
    json!({ "width": shot.width, "height": shot.height, "shape": shot.shape.as_str(), "badge": true }).to_string()
}

/// 🔑️ The framing the scene window owes: it changes with the active model, so opening a document or activating an
/// asset frames it, and with every explicit request; unrelated edits and the user's own camera moves keep it.
fn framing_revision(snapshot: &ShootingSnapshot, cfg: &ShootingConfig) -> u32 {
    let model = crate::active_asset(snapshot).into_iter().flat_map(|asset| asset.id.bytes().chain(asset.url.bytes()));
    model.fold(0x811c_9dc5_u32, |digest, byte| (digest ^ u32::from(byte)).wrapping_mul(0x0100_0193)).wrapping_add(cfg.fit_revision & !CAMERA_POSED)
}

fn shooting_fit_json(snapshot: &ShootingSnapshot, cfg: &ShootingConfig) -> String {
    json!({ "enabled": cfg.center_model, "revision": framing_revision(snapshot, cfg), "padding": 1.25 }).to_string()
}

pub fn render(snapshot: &ShootingSnapshot, cfg: &ShootingConfig, active_utility: &str, locale: semio_plugin::Locale, transient: &ShootingTransient, selected_assets: &[String]) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    semio_plugin::scene_surface(
        SHOOTING_PLAY_SURFACE_SCENE,
        semio_ui_contract::SurfaceKind::World3d,
        &World3dScene {
            environment_json: Some(shooting_environment_json(snapshot)),
            frame_json: crate::active_shot(snapshot).map(shooting_frame_json),
            fit_json: Some(shooting_fit_json(snapshot, cfg)),
            domain_id: Some(SHOOTING_INTERACTION_DOMAIN.into()),
            domain_granularity_id: Some(SHOOTING_ASSET_GRANULARITY.into()),
            modelling_options: crate::active_shot(snapshot).and_then(section_options),
            ..world3d_scene(camera_json(&cfg.camera), world_meshes_json(snapshot, selected_assets, transient), world_instances_json(snapshot, selected_assets), world_selection_json(snapshot, active_utility, selected_assets, &transient.models), &WorldSunConfig::default())
        },
        semio_plugin::surface_name(locale, "Scene", "Szene"),
        None,
    )
}
//#endregion 🔖️Render

//#region 🧪️Tests

//#endregion 🧪️Tests
