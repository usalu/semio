//! 🧊️ BIM model viewer world window: the read-only World3d surface of the `element-solids` inference, built by the scene builder the editor
//! uses too (`crate::render::world`, mounted at the artifact level; this file imports nothing from the sibling editor surface). It owns the
//! window configuration (orbit, projection preset bank, hidden storeys) and its chrome (projection tree, storey visibility toggles); the
//! camera and the other configuration verbs travel the retained window-config route declared by the viewer root.

use semio_s_artifact_bim_model_tests_5::render::world::{scene, scene_cached, SolidCache, SolidCensus, WorldView};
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
    scene_surface(SURFACE_ID, semio_ui_contract::SurfaceKind::World3d, &scene_of(snapshot, inference, config, marks), surface_name(locale), None)
}

/// 🚚️ Renders the addressed viewer world through bounded window resource pages.
pub fn render_with_resources(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimViewerWorldWindowConfig, marks: &Marks, locale: semio_plugin::Locale, requests: &semio_plugin::WindowResourceRequests<'_>) -> UiAssemblyResult<BuiltNode> {
    render_pages(&pages_of(snapshot, inference, config, marks, None, &mut SolidCache::default(), requests.window_id)?, locale, requests)
}

fn surface_name(locale: semio_plugin::Locale) -> &'static str {
    semio_plugin::surface_name(locale, "Model view", "Modellansicht")
}

fn scene_of(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimViewerWorldWindowConfig, marks: &Marks) -> semio_plugin::World3dScene {
    scene(snapshot, &inference.element_solids, &view_of(config, marks))
}

fn view_of<'a>(config: &'a config::BimViewerWorldWindowConfig, marks: &'a Marks) -> WorldView<'a> {
    WorldView { orbit: config.framed.then_some(&config.orbit), projection: &config.projection, hidden_storeys: &config.hidden_storeys, hidden_elements: &config.hidden_elements, isolated_elements: &config.isolated_elements, selected: &marks.selected, hovered: &marks.hovered }
}
//#endregion 🔖️Render

//#region 🔖️Pages
/// 🔑️ Everything the scene of a viewer world window depends on: the committed revision of the model (and with it the inference), the whole window configuration and the selection and hover marks. The window itself keys the slot that holds it, and the locale only names the surface when a page is published.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneKey {
    revision: [u8; 32],
    config: config::BimViewerWorldWindowConfig,
    marks: Marks,
}

impl SceneKey {
    pub fn of(revision: [u8; 32], config: &config::BimViewerWorldWindowConfig, marks: &Marks) -> Self {
        Self { revision, config: config.clone(), marks: marks.clone() }
    }
}

/// 🧳️ What one viewer instance keeps to draw: the prepared scene of each world window, the mesh text they share and the drawing of each plan window. Closed with the instance.
#[derive(Default)]
pub struct SceneOwner {
    scenes: semio_plugin::ScenePageSlots<SceneKey, semio_plugin::World3dScene>,
    meshes: SolidCache,
    pub layers: crate::viewer::bim::modes::view::windows::plan::LayerSlots,
}

impl semio_plugin::ArtifactInstanceOperationOwner for SceneOwner {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn retirement_demands(&self, _body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(semio_framework_value::RetirementDemand::default())
    }

    fn maintenance_step(&mut self, _cx: &mut semio_framework_job::StepContext<'_>, _grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<semio_plugin::PluginLifecycleStep, semio_plugin::PluginLifecycleFailure> {
        Ok(semio_plugin::PluginLifecycleStep::Complete(Default::default()))
    }

    fn close_step(&mut self, _cx: &mut semio_framework_job::StepContext<'_>, _grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<semio_plugin::PluginLifecycleStep, semio_plugin::PluginLifecycleFailure> {
        self.scenes.clear();
        self.meshes.clear();
        self.layers.clear();
        Ok(semio_plugin::PluginLifecycleStep::Complete(Default::default()))
    }

    fn terminal_is_empty(&self) -> bool {
        self.scenes.is_empty() && self.meshes.is_empty() && self.layers.is_empty()
    }
}

/// 🧊️ Builds the scene of the window and splits it, with the mesh content it names, into resource pages once; a solid's text comes from `meshes`.
pub fn pages_of(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimViewerWorldWindowConfig, marks: &Marks, committed: Option<[u8; 32]>, meshes: &mut SolidCache, window_id: &str) -> UiAssemblyResult<semio_plugin::PreparedScenePages<semio_plugin::World3dScene>> {
    let (scene, content) = scene_cached(snapshot, &inference.element_solids, &view_of(config, marks), committed, meshes)?;
    semio_plugin::prepare_scene_pages_with_content(SURFACE_ID, scene, content, window_id)
}

/// 🗃️ Runs `build` with the mesh cache of `instance`, or with a fresh one when there is none.
pub fn with_meshes<T>(instance: Option<&semio_plugin::ArtifactInstanceOperationOwnerHandle>, build: impl FnOnce(&mut SolidCache) -> T) -> T {
    let mut meshes = SolidCache::default();
    let swap = |meshes: &mut SolidCache| {
        if let Some(instance) = instance {
            let _ = instance.with_mut::<SceneOwner, _>(|owner| {
                std::mem::swap(meshes, &mut owner.meshes);
                Ok(())
            });
        }
    };
    swap(&mut meshes);
    let built = build(&mut meshes);
    swap(&mut meshes);
    built
}

/// 🧱️ How many solid meshes `instance` serialised and reused so far.
pub fn mesh_census(instance: &semio_plugin::ArtifactInstanceOperationOwnerHandle) -> SolidCensus {
    instance.with_mut::<SceneOwner, _>(|owner| Ok(owner.meshes.census())).unwrap_or_default()
}

/// ♻️ The pages of `window` for `key`, kept by the instance while the key holds (see [`semio_plugin::scene_pages_once`]).
pub fn kept_pages(instance: Option<&semio_plugin::ArtifactInstanceOperationOwnerHandle>, window: &str, key: Option<SceneKey>, build: impl FnOnce() -> UiAssemblyResult<semio_plugin::PreparedScenePages<semio_plugin::World3dScene>>) -> UiAssemblyResult<std::sync::Arc<semio_plugin::PreparedScenePages<semio_plugin::World3dScene>>> {
    semio_plugin::scene_pages_once(
        |act| {
            if let Some(instance) = instance {
                let _ = instance.with_mut::<SceneOwner, _>(|owner| {
                    act(&mut owner.scenes);
                    Ok(())
                });
            }
        },
        window,
        key,
        build,
    )
}

/// 🧮️ How many prepared scenes `instance` built and reused so far.
pub fn scene_census(instance: &semio_plugin::ArtifactInstanceOperationOwnerHandle) -> semio_plugin::ScenePageCensus {
    instance.with_mut::<SceneOwner, _>(|owner| Ok(owner.scenes.census())).unwrap_or_default()
}

/// 🚚️ Publishes the page `requests` ask for from the prepared scene of the window.
pub fn render_pages(pages: &semio_plugin::PreparedScenePages<semio_plugin::World3dScene>, locale: semio_plugin::Locale, requests: &semio_plugin::WindowResourceRequests<'_>) -> UiAssemblyResult<BuiltNode> {
    semio_plugin::scene_surface_from_pages(SURFACE_ID, semio_ui_contract::SurfaceKind::World3d, pages, surface_name(locale), None, requests)
}
//#endregion 🔖️Pages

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
    let mut measures = vec![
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
    ];
    if !(config.hidden_elements.is_empty() && config.isolated_elements.is_empty()) {
        measures.push(WindowMeasure::Toggle { id: format!("{MEASURE_PREFIX}-measure-show-all"), icon_id: "eye".into(), label: Some(labels.show_all_elements.as_str().to_string()), pressed: true, text: None, on_change: action("showAllElements", None) });
    }
    measures
}
//#endregion 🔖️Measures


