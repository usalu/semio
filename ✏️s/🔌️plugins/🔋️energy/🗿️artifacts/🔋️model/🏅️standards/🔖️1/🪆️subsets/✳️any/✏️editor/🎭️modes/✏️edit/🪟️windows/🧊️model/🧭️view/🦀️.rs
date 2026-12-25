//! 🧭️ The two views of the 3d model window as commands: an orthographic plan (straight down, north up) and back to
//! perspective and the 3d pose the user left. A view is window state, so it is never document data and never enters undo.

use super::config::{EnergyModelCameraPose, EnergyModelWindowConfig, EnergyModelWindowConfigMutation, EnergyModelWindowConfigOwner, ShowView};
use super::gestures::session::Tool;
use crate::editor_commands::{localized, refusal};
pub use crate::editor_commands::{VIEW_3D_ACTION_ID, VIEW_PLAN_ACTION_ID};
use crate::scene::EnergySceneModel;
use semio_plugin::{ActionKind, CommandDefinition, Fault, ViewModel, WindowConfigMutation, World3dScene, WorldProjectionConfig};
use semio_ui_locale::{Locale, LocalizedLabel};

/// ⌨️ The keys of the two views.
pub const KEYBINDINGS: &[(&str, &str)] = &[("shift+p", VIEW_PLAN_ACTION_ID), ("shift+o", VIEW_3D_ACTION_ID)];

const PLAN_UP: [f64; 3] = [0.0, 1.0, 0.0];
const PLAN_CLEARANCE_M: f64 = 10.0;
const PLAN_ZOOM: f64 = 50.0;
const EMPTY_DISTANCE_M: f64 = 8.0;

/// 📜️ The view commands, reachable from any window and the command palette.
pub fn command_definitions() -> Vec<CommandDefinition> {
    let command = |id: &str, en: &str, de: &str, describe_en: &str, describe_de: &str| CommandDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), "view", ActionKind::View).describe(LocalizedLabel::native(describe_en, describe_de));
    vec![
        command(VIEW_PLAN_ACTION_ID, "View plan", "Draufsicht", "Looks straight down on the model without perspective, north up.", "Blickt senkrecht von oben ohne Perspektive auf das Modell, Norden oben."),
        command(VIEW_3D_ACTION_ID, "View 3D", "3D-Ansicht", "Returns to the perspective view you left.", "Kehrt zur verlassenen perspektivischen Ansicht zurück."),
    ]
}

/// 📦️ Bounds of every surface, window and shading vertex.
fn bounds(model: &impl EnergySceneModel) -> Option<([f64; 3], [f64; 3])> {
    model.surfaces().flat_map(|surface| surface.vertices_m.iter()).chain(model.fenestrations().flat_map(|window| window.vertices_m.iter())).chain(model.shading_surfaces().flat_map(|shading| shading.vertices_m.iter())).fold(None, |bounds, vertex| {
        let (low, high) = bounds.unwrap_or((*vertex, *vertex));
        Some((std::array::from_fn(|axis| low[axis].min(vertex[axis])), std::array::from_fn(|axis| high[axis].max(vertex[axis]))))
    })
}

/// 🗺️ The camera above the middle of the footprint; the host fits the parallel zoom to its own viewport.
pub fn plan_pose(model: &impl EnergySceneModel) -> EnergyModelCameraPose {
    let (low, high) = bounds(model).unwrap_or_default();
    let centre = [(low[0] + high[0]) / 2.0, (low[1] + high[1]) / 2.0];
    let height = (high[0] - low[0]).max(high[1] - low[1]).max(PLAN_CLEARANCE_M);
    EnergyModelCameraPose { position: [centre[0], centre[1], high[2] + height], target: [centre[0], centre[1], low[2]], zoom: PLAN_ZOOM }
}

/// 🧊️ The three-quarter pose a window shows before it was ever moved ([`crate::scene::energy_model_camera_json`]).
pub fn model_pose(model: &impl EnergySceneModel) -> EnergyModelCameraPose {
    let (centre, distance) = match crate::scene::energy_model_bounds(model) {
        Some((low, high)) => (std::array::from_fn(|axis| (low[axis] + high[axis]) / 2.0), crate::scene::energy_model_extent(model) * 1.8),
        None => ([0.0; 3], EMPTY_DISTANCE_M),
    };
    EnergyModelCameraPose { position: [centre[0] + distance, centre[1] - distance, centre[2] + distance * 0.7], target: centre, zoom: 1.0 }
}

/// 🎯️ The 3d windows a view command addresses: the calling one, else the focused one, else every one.
pub fn targets(view: &ViewModel) -> Vec<&str> {
    let models: Vec<&str> = view.window_instances.iter().filter(|window| window.window_kind_id == super::WINDOW_KIND_ID).map(|window| window.id.as_str()).collect();
    match [view.window_id.as_deref(), view.focused_window_id.as_deref()].into_iter().flatten().find(|id| models.contains(id)) {
        Some(id) => vec![id],
        None => models,
    }
}

/// 🎥️ The window config writes that show the plan (`plan`) or the 3d view in the addressed windows.
pub fn mutations(plan: bool, model: &impl EnergySceneModel, view: Option<&ViewModel>) -> Result<Vec<WindowConfigMutation>, Fault> {
    let windows = view.map(targets).unwrap_or_default();
    if windows.is_empty() {
        return Err(localized(refusal("energy.model.3d.window-required", "this view needs an open 3d model window", "diese Ansicht braucht ein geöffnetes 3D-Modellfenster"), view.map(|view| view.locale)));
    }
    let preset = if plan { plan_pose(model) } else { model_pose(model) };
    Ok(windows.into_iter().map(|window| WindowConfigMutation::of::<EnergyModelWindowConfigOwner>(window, EnergyModelWindowConfigMutation::ShowView(ShowView { plan, preset }))).collect())
}

/// 🪟️ What the status line says instead while the draw-window tool is armed in the plan, where no wall can be drawn on.
pub fn plan_hint(window: Option<&EnergyModelWindowConfig>, tool: Tool, locale: Locale) -> Option<&'static str> {
    (tool == Tool::DrawWindow && window.is_some_and(|window| window.view.plan)).then_some(match locale {
        Locale::En => "Walls are edge-on in the plan view. Press Shift+O for the 3D view, or use the command “Add window by values”.",
        Locale::De => "In der Draufsicht stehen die Wände hochkant. Mit Umschalt+O zur 3D-Ansicht wechseln oder den Befehl „Fenster nach Werten hinzufügen“ verwenden.",
    })
}

/// 🖼️ Publishes the window's camera into `scene`, parallel in the plan. The host's auto-fit stands aside in the plan and
/// while a view command's pose is still the stored one.
pub fn apply(scene: &mut World3dScene, window: &EnergyModelWindowConfig) {
    let Some(camera) = window.camera else { return };
    scene.camera_json = if window.view.plan {
        let projection = WorldProjectionConfig { kind: "orthographic".into(), orthographic_view: "plan".into(), ..Default::default() };
        semio_plugin::world3d_camera_projection_json(camera.position, camera.target, Some(PLAN_UP), camera.zoom, &projection)
    } else {
        camera.scene_camera_json()
    };
    if window.view.plan || (!window.view.framed && window.view.published == Some(camera)) {
        scene.fit_json = None;
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
