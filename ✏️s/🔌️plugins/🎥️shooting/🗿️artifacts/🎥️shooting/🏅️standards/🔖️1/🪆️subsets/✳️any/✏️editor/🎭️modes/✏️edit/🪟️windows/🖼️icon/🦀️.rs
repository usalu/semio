//! 🖼️ Shooting play app — the icon-render preview window: the active shot's rendered output.

use crate::editor::shooting::config::ShootingConfig;
use crate::editor::shooting::modes::edit::windows::icon::options;
use crate::editor::shooting::terminology::ShootingLabels;
use crate::standards::v1::subsets::any::io::text::snapshot::shooting_icon_render_request_json;
use crate::ShootingSnapshot;
use semio_plugin::IconRenderScene;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::WindowEngagement;
use semio_plugin::WindowEngagementInput;
use semio_plugin::WindowEngagementStatus;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowMeasure;
use semio_plugin::WindowOptions;

//#region 🔖️Constants
pub const SHOOTING_PLAY_WINDOW_ICON: &str = "shooting-icon";
pub const SHOOTING_PLAY_BODY_ICON: &str = "shooting.play.icon";
const SHOOTING_PLAY_SURFACE_ICON: &str = "shooting.play.icon";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::shooting::create_shooting_app`. `options.measures`
/// stays empty here on purpose: shooting's measures are config-derived and rebuilt per frame by
/// [`window_measures`], not frozen into the manifest.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: SHOOTING_PLAY_WINDOW_ICON.into(),
        label: LocalizedLabel::native("Icon", "Symbol"),
        body_key: SHOOTING_PLAY_BODY_ICON.into(),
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

/// 🎚️ The live chrome measures for this window, collected from its `☑️options/*` components.
pub fn window_measures(snapshot: &ShootingSnapshot, labels: &ShootingLabels) -> Vec<WindowMeasure> {
    vec![options::shot::measure(snapshot, labels), options::format::measure(snapshot, labels), options::shape::measure(snapshot, labels)]
}

pub fn engagement(snapshot: &ShootingSnapshot, labels: &ShootingLabels) -> WindowEngagement {
    let shot = crate::active_shot(snapshot);
    WindowEngagement {
        session_active: Some(true),
        options: None,
        input: Some(WindowEngagementInput {
            id: Some("shooting.shot-label".into()),
            value: shot.map(|entry| entry.label.clone()),
            placeholder: Some(labels.shot_label_placeholder.into()),
            disabled: Some(shot.is_none()),
            on_change: Some(crate::editor::shooting::ui_helpers_and_io::shooting_window_action("setActiveShotLabel", None)),
            on_submit: None,
            on_repeat_last: None,
            on_abort: None,
        }),
        control: None,
        controls: None,
        status: Some(vec![WindowEngagementStatus { id: "shooting.status.icon".into(), text: shot.map_or_else(|| labels.no_shot.into(), |entry| format!("{}×{} {}", entry.width, entry.height, entry.format.to_uppercase())) }]),
        possible_engagements: None,
        requested_utility: None,
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
pub fn render(snapshot: &ShootingSnapshot, cfg: &ShootingConfig, locale: semio_plugin::Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let (request_json, footer) = match (crate::active_shot(snapshot), crate::active_asset(snapshot)) {
        (Some(shot), Some(asset)) => (shooting_icon_render_request_json(snapshot, shot, asset, &cfg.camera, cfg.center_model), Some(format!("{} · {}×{} · {}", shot.label, shot.width, shot.height, shot.format.to_uppercase()))),
        _ => ("null".into(), None),
    };
    semio_plugin::scene_surface(SHOOTING_PLAY_SURFACE_ICON, semio_ui_contract::SurfaceKind::IconRender, &IconRenderScene { request_json, footer, frame_json: None, lanes: Vec::new() }, semio_plugin::surface_name(locale, "Icon", "Symbol"), None)
}
//#endregion 🔖️Render

//#region 🧪️Tests

//#endregion 🧪️Tests
