//! 🗺️ BIM model viewer plan window: the read-only Canvas2d surface of the `plan-linework` inference of one storey, built by the layer builder
//! the editor uses too (`crate::render::plan`, mounted at the artifact level; this file imports nothing from the sibling editor surface). It
//! owns the window configuration (storey and viewport) and its chrome (storey picker); the camera and the storey verbs travel the retained
//! window-config route declared by the viewer root.

use semio_s_artifact_bim_model_plan_linework::render::plan::{layers_json, scene};
use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::plan_linework::PlanLinework;
use semio_s_artifact_bim_model_tests::viewer::bim::terminology::BimViewerLabels;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::{scene_surface, ActionDescriptor, BuiltNode, MeasureSelectItem, SurfaceKind, UiAssemblyResult, WindowKindDefinition, WindowMeasure, WindowOptions};

#[path = "🎚️config/🦀️.rs"]
pub mod config;

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = "bim-view-plan";
pub const BODY_KEY: &str = "bim.view.plan";
const SURFACE_ID: &str = "bim.view.canvas2d/plan";
const MEASURE_STOREY: &str = "bim-view-measure-plan-storey";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the viewer manifest by `crate::viewer::bim::create_bim_viewer`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW_KIND_ID.into(),
        label: BimViewerLabels::localized(|labels| labels.window_plan),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::Canvas2d,
        icon_id: "bim-plan".into(),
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
/// 🔑️ What the drawing of a plan window depends on: the committed revision, the storey and the hide and isolate lists. Selection, hover and the camera are not part of it.
#[derive(Clone, Debug, PartialEq)]
pub struct LayerKey {
    revision: [u8; 32],
    storey: Option<String>,
    hidden: Vec<String>,
    isolated: Vec<String>,
}

impl LayerKey {
    pub fn of(revision: [u8; 32], snapshot: &ModelSnapshot, config: &config::BimViewerPlanWindowConfig) -> Self {
        Self { revision, storey: semio_s_artifact_bim_model_tests_5::render::plan_storey(snapshot, &config.storey), hidden: config.hidden_elements.clone(), isolated: config.isolated_elements.clone() }
    }
}

/// 🧊️ The drawing of a plan window: its filtered linework and the JSON of its layers.
#[derive(Clone, Debug, PartialEq)]
pub struct StaticLayer {
    linework: Option<PlanLinework>,
    json: String,
}

/// 🗃️ The drawing of each plan window of one viewer instance.
pub type LayerSlots = std::collections::BTreeMap<String, (LayerKey, std::sync::Arc<StaticLayer>)>;

/// 🧊️ The linework of the configured storey without the hidden and the not isolated elements, and its layers.
pub fn static_layer(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimViewerPlanWindowConfig) -> StaticLayer {
    let linework = semio_s_artifact_bim_model_tests_5::render::plan_storey(snapshot, &config.storey).and_then(|storey| inference.plan_linework.get(&storey)).map(|plan| {
        let shown = semio_s_artifact_bim_model_tests_5::render::Shown::of(snapshot, &config.hidden_elements, &config.isolated_elements);
        let mut lines = plan.clone();
        lines.regions.retain(|region| shown.element(&region.element));
        lines.polylines.retain(|line| shown.element(&line.element));
        lines.texts.retain(|text| shown.element(&text.element));
        lines
    });
    StaticLayer { json: layers_json(linework.as_ref()), linework }
}

/// 🪟️ Publishes the plan window: the drawing as the layers lane, the selection and hover marks as the overlay lane above it.
pub fn compose(layer: &StaticLayer, config: &config::BimViewerPlanWindowConfig, selected: &[String], hovered: &[String], locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    let scene = scene(layer.linework.as_ref(), layer.json.clone(), &config.viewport, config.framed, selected, hovered);
    scene_surface(SURFACE_ID, semio_ui_contract::SurfaceKind::Canvas2d, &scene, semio_plugin::surface_name(locale, "Floor plan", "Grundriss"), None)
}

/// 🗺️ Pure `ModelSnapshot × ModelInference × window configuration × marks -> Canvas2d surface` of the plan of the configured storey.
pub fn render(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimViewerPlanWindowConfig, selected: &[String], hovered: &[String], locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    compose(&static_layer(snapshot, inference, config), config, selected, hovered, locale)
}
//#endregion 🔖️Render

//#region 🔖️Measures
/// 🎚️ The window chrome: the storey picker.
pub fn measures(snapshot: &ModelSnapshot, config: &config::BimViewerPlanWindowConfig, labels: &BimViewerLabels, action: impl Fn(&str, Option<semio_plugin::DslValue>) -> ActionDescriptor) -> Vec<WindowMeasure> {
    let items = semio_s_artifact_bim_model_tests_5::render::storeys(snapshot).into_iter().map(|row| MeasureSelectItem { id: format!("{MEASURE_STOREY}-{}", row.id), value: row.id, label: row.name }).collect();
    let mut measures = vec![WindowMeasure::Select {
        id: MEASURE_STOREY.into(),
        label: Some(labels.storey.into()),
        value: semio_s_artifact_bim_model_tests_5::render::plan_storey(snapshot, &config.storey).unwrap_or_default(),
        items,
        on_change: action("setPlanStorey", None),
    }];
    if !(config.hidden_elements.is_empty() && config.isolated_elements.is_empty()) {
        measures.push(WindowMeasure::Toggle { id: format!("{MEASURE_STOREY}-show-all"), icon_id: "eye".into(), label: Some(labels.show_all_elements.as_str().to_string()), pressed: true, text: None, on_change: action("showAllElements", None) });
    }
    measures
}
//#endregion 🔖️Measures


