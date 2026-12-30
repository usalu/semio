//! 🖼️ Shooting viewer — the Drawing window: the shots of the document as drawings of the active asset, read only. The
//! shot chooser is the framework's `shots` selection, so choosing one never writes the document.

use crate::standards::v1::subsets::any::io::text::snapshot::shooting_drawing_window;
use crate::{ShootingCamera, ShootingShot, ShootingSnapshot};
use semio_framework_value::DslValue;
use semio_plugin::IconRenderScene;
use semio_plugin::SurfaceKind;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowMeasure;
use semio_plugin::WindowOptions;
use semio_ui_locale::LocalizedLabel;

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = "shooting-view-drawing";
pub const BODY_KEY: &str = "shooting.view.drawing";
const SURFACE_ID: &str = "shooting.view.drawing";
pub const SHOT_DOMAIN: &str = "shots";
pub const SHOT_GRANULARITY: &str = "shot";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the viewer manifest by `crate::viewer::shooting::create_shooting_viewer`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW_KIND_ID.into(),
        label: LocalizedLabel::native("Drawing", "Zeichnung"),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::IconRender,
        icon_id: "image".into(),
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

/// 🎯️ The shot the viewer shows: the chosen one, else the document's active one.
pub fn chosen_shot<'a>(snapshot: &'a ShootingSnapshot, chosen: &[String]) -> Option<&'a ShootingShot> {
    chosen.iter().find_map(|id| snapshot.shots.iter().find(|shot| &shot.id == id)).or_else(|| crate::active_shot(snapshot))
}

/// 🎚️ The shot chooser: one toggle per shot, pressed on the shown one.
pub fn window_measures(snapshot: &ShootingSnapshot, chosen: &[String], controller_id: &str, locale: semio_plugin::Locale) -> Vec<WindowMeasure> {
    let shown = chosen_shot(snapshot, chosen).map(|shot| shot.id.as_str());
    let text = |value: &str| DslValue::String(value.into());
    let toggles = snapshot
        .shots
        .iter()
        .map(|shot| {
            let target = DslValue::object([("granularity".to_string(), text(SHOT_GRANULARITY)), ("id".to_string(), text(&shot.id))]);
            let targets = semio_framework_pack_json::to_json_string(&DslValue::Array(vec![target]));
            let args = DslValue::object([("domainId".to_string(), text(SHOT_DOMAIN)), ("targets".to_string(), text(&targets)), ("merge".to_string(), text("replace")), ("method".to_string(), text("pick"))]);
            WindowMeasure::Toggle {
                id: format!("shooting.view.shot.{}", shot.id),
                icon_id: "image".into(),
                label: Some(shot.label.clone()),
                pressed: shown == Some(shot.id.as_str()),
                text: None,
                on_change: semio_plugin::ActionDescriptor { controller_id: controller_id.into(), action: semio_plugin::INTERACTION_SELECT_ACTION_ID.into(), args: Some(args) },
            }
        })
        .collect();
    let label = match locale {
        semio_plugin::Locale::De => "Aufnahme",
        _ => "Shot",
    };
    vec![WindowMeasure::measure_group("shooting.view.shots", label, toggles)]
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🖼️ The drawing of the shown shot, asked from the host with the same request the editor's drawing window makes.
pub fn render(snapshot: &ShootingSnapshot, chosen: &[String], locale: semio_plugin::Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let (request_json, footer) = shooting_drawing_window(snapshot, chosen_shot(snapshot, chosen), &ShootingCamera::default(), true);
    semio_plugin::scene_surface(SURFACE_ID, semio_ui_contract::SurfaceKind::IconRender, &IconRenderScene { request_json, footer, frame_json: None, lanes: Vec::new() }, semio_plugin::surface_name(locale, "Drawing", "Zeichnung"), None)
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
