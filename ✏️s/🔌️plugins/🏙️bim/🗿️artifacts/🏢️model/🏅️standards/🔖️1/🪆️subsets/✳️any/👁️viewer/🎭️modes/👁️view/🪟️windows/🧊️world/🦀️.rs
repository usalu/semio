//! 🧊️ BIM model viewer world window: the read-only World3d surface of the `element-solids` inference, built by the scene builder the editor
//! uses too (`crate::render::world`, mounted at the artifact level; this file imports nothing from the sibling editor surface). It owns the
//! window configuration (orbit, projection preset bank, hidden storeys) and its chrome (projection tree, storey visibility toggles); the
//! camera and the other configuration verbs travel the retained window-config route declared by the viewer root.

use semio_s_artifact_bim_model_tests_5::render::world::{scene, WorldView};
use semio_s_artifact_bim_model_tests::viewer::bim::terminology::BimViewerLabels;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::{scene_surface, world3d_projection_measures, ActionDescriptor, BuiltNode, SurfaceKind, UiAssemblyResult, WindowKindDefinition, WindowMeasure, WindowOptions};

#[path = "🎚️config/🦀️.rs"]
pub mod config;

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = "bim-view-world";
pub const BODY_KEY: &str = "bim.view.world";
const SURFACE_ID: &str = "bim.view.world3d/world";
const MEASURE_PREFIX: &str = "bim-view";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the viewer manifest by `crate::viewer::bim::create_bim_viewer`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW_KIND_ID.into(),
        label: BimViewerLabels::localized(|labels| labels.window_world),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::World3d,
        icon_id: "bim-world".into(),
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
/// 👁️ The framework selection and hover marks a render paints.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Marks {
    pub selected: Vec<String>,
    pub hovered: Vec<String>,
}

/// 👁️ Pure `ModelSnapshot × ModelInference × window configuration × marks -> World3d surface`.
pub fn render(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimViewerWorldWindowConfig, marks: &Marks, locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    let view = WorldView { orbit: config.framed.then_some(&config.orbit), projection: &config.projection, hidden_storeys: &config.hidden_storeys, selected: &marks.selected, hovered: &marks.hovered };
    scene_surface(SURFACE_ID, semio_ui_contract::SurfaceKind::World3d, &scene(snapshot, &inference.element_solids, &view), semio_plugin::surface_name(locale, "Model view", "Modellansicht"), None)
}
/// 🚚️ Renders the addressed viewer world through bounded window resource pages.
pub fn render_with_resources(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimViewerWorldWindowConfig, marks: &Marks, locale: semio_plugin::Locale, requests: &semio_plugin::WindowResourceRequests<'_>) -> UiAssemblyResult<BuiltNode> {
    let view = WorldView { orbit: config.framed.then_some(&config.orbit), projection: &config.projection, hidden_storeys: &config.hidden_storeys, selected: &marks.selected, hovered: &marks.hovered };
    semio_plugin::scene_surface_with_resources(SURFACE_ID, semio_ui_contract::SurfaceKind::World3d, &scene(snapshot, &inference.element_solids, &view), semio_plugin::surface_name(locale, "Model view", "Modellansicht"), None, requests)
}
//#endregion 🔖️Render

//#region 🔖️Measures
/// 🎚️ The window chrome: the projection preset tree and one visibility toggle per storey.
pub fn measures(snapshot: &ModelSnapshot, config: &config::BimViewerWorldWindowConfig, labels: &BimViewerLabels, action: impl Fn(&str, Option<semio_plugin::DslValue>) -> ActionDescriptor + Copy) -> Vec<WindowMeasure> {
    let toggles = semio_s_artifact_bim_model_tests_5::render::storeys(snapshot)
        .into_iter()
        .map(|row| WindowMeasure::Toggle {
            id: format!("{MEASURE_PREFIX}-measure-storey-{}", row.id),
            icon_id: "layers".into(),
            label: Some(row.name),
            pressed: config.shows(&row.id),
            text: None,
            on_change: action("setStoreyVisible", Some(semio_plugin::DslValue::object([("storey".to_string(), semio_plugin::DslValue::String(row.id))]))),
        })
        .collect();
    vec![
        world3d_projection_measures(MEASURE_PREFIX, &config.projection, labels.locale(), action),
        WindowMeasure::Group {
            id: format!("{MEASURE_PREFIX}-measure-storeys"),
            label: labels.storeys.into(),
            default_open: Some(true),
            active_utility_id: None,
            value: None,
            min: None,
            max: None,
            step: None,
            ready: None,
            loading: None,
            waiting: None,
            on_change: None,
            children: toggles,
        },
    ]
}
//#endregion 🔖️Measures


