//! 📐️ BIM section window: one authored section or elevation view on a `Canvas2d` surface. It paints the `view-linework` inference of the configured view: the poché of the solids the plane cuts, what lies behind the
//! plane with its hidden lines removed, and the storey levels as datum lines. The drawing is in the coordinates of the view, `u` running to the right along the plane and the elevation above the building datum running up, and
//! the selection is highlighted by element id in the canvas overlay lane above the unchanged drawing. Nothing here computes geometry: a view without linework paints nothing, and the plane itself is authored in the view, never in this window.

#[path = "🎚️config/🦀️.rs"]
pub mod config;

use semio_s_artifact_bim_model_interaction::editor::bim::interaction::BIM_ELEMENT_DOMAIN;
use crate::editor::bim::kit::{visible_in_options, Shown, meta_record, text_record, Colour, Ink, Medium};
use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::ViewPlane;
use semio_plugin::DslValue;
use semio_plugin::InteractionRef;
use semio_plugin::SurfaceKind;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = crate::editor::bim::utilities::window_kinds::SECTION;
pub const BODY_KEY: &str = "bim.edit.section";
const SURFACE_ID: &str = "bim.edit.section2d/section";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::bim::create_bim_app`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: crate::editor::bim::utilities::initial(),
        id: WINDOW_KIND_ID.into(),
        label: BimLabels::localized(|labels| labels.window_section),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::Canvas2d,
        icon_id: "scissors".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: crate::editor::bim::utilities::for_window(WINDOW_KIND_ID),
        interactions: vec![InteractionRef::new(BIM_ELEMENT_DOMAIN)],
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️View
/// 📐️ Every section and elevation view of the model in browser order: by building, sections before elevations, then name.
pub fn vertical_views(snapshot: &ModelSnapshot) -> Vec<String> {
    let mut rows: Vec<(&String, bool, &String, &String)> = snapshot.views.iter().filter(|(_, view)| view.kind.is_vertical() && view.plane.is_some()).map(|(id, view)| (&view.building, view.kind == semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::ViewKind::Elevation, &view.name, id)).collect();
    rows.sort();
    rows.into_iter().map(|row| row.3.clone()).collect()
}

/// 📐️ The view a section window shows: its configured one while it still is a section or elevation, else the first one in browser order; none when the model has no such view.
pub fn active_view(snapshot: &ModelSnapshot, config: &config::BimSectionWindowConfig) -> Option<String> {
    if snapshot.views.get(&config.view).is_some_and(|view| view.kind.is_vertical() && view.plane.is_some()) {
        return Some(config.view.clone());
    }
    vertical_views(snapshot).into_iter().next()
}

/// 📐️ The plane of the view a section window shows.
pub fn plane_of(snapshot: &ModelSnapshot, config: &config::BimSectionWindowConfig) -> Option<ViewPlane> {
    active_view(snapshot, config).and_then(|id| snapshot.views.get(&id)).and_then(|view| view.plane)
}
//#endregion 🔖️View

//#region 🔖️Render
/// 🎨️ The static records of the section: the utility meta record, then the layers of the view's drawing, nothing marked.
pub fn records(drawing: Option<&semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::view_linework::ViewLinework>, utility: &str, labels: &BimLabels) -> Vec<DslValue> {
    let mut records = vec![meta_record(utility)];
    match drawing {
        Some(drawing) => records.extend(semio_s_artifact_bim_model_plan_linework::render::plan::layers(&drawing.lines, &[], Medium::Screen)),
        None => records.push(text_record("empty", (0.0, 0.0), labels.empty_section.as_str(), semio_s_artifact_bim_model_plan_linework::render::plan::TEXT_SIZE * 2.0, Colour::Ink(Ink::Muted, 1.0))),
    }
    records
}

/// 📐️ Renders the section window.
#[allow(clippy::too_many_arguments)]
pub fn render(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimSectionWindowConfig, selection: &[String], utility: &str, revision: u32, labels: &BimLabels, locale: semio_plugin::Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    render_over(snapshot, inference, config, selection, utility, revision, labels, locale, &[])
}

/// 📐️ [`render`] with the records of the authoring overlay (storey top handles, the gesture preview) painted last, over everything.
#[allow(clippy::too_many_arguments)]
pub fn render_over(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimSectionWindowConfig, selection: &[String], utility: &str, revision: u32, labels: &BimLabels, locale: semio_plugin::Locale, overlay: &[DslValue]) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let scene = scene_of(snapshot, inference, config, selection, utility, revision, labels, overlay);
    semio_plugin::scene_surface(SURFACE_ID, semio_plugin::app::SurfaceKind::Canvas2d, &scene, surface_name(locale), None)
}

/// 🚚️ Renders the complete section through the requesting window's bounded scene resources.
#[allow(clippy::too_many_arguments)]
pub fn render_over_with_resources(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimSectionWindowConfig, selection: &[String], utility: &str, revision: u32, labels: &BimLabels, locale: semio_plugin::Locale, overlay: &[DslValue], requests: &semio_plugin::WindowResourceRequests<'_>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    render_pages(&pages_over(snapshot, inference, config, selection, utility, revision, labels, overlay, requests.window_id)?, locale, requests)
}

/// 🔑️ Everything the drawing of a section window depends on: the committed revision of the model (and with it the inference), the whole window configuration (view, camera, framing), the selection, the utility, the framing revision, the one localized text it paints and the overlay records. The window itself keys the slot that holds it.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneKey {
    revision: [u8; 32],
    config: config::BimSectionWindowConfig,
    selection: Vec<String>,
    utility: String,
    framing: u32,
    empty: String,
    overlay: Vec<DslValue>,
}

impl SceneKey {
    #[allow(clippy::too_many_arguments)]
    pub fn of(revision: [u8; 32], config: &config::BimSectionWindowConfig, selection: &[String], utility: &str, framing: u32, labels: &BimLabels, overlay: &[DslValue]) -> Self {
        Self { revision, config: config.clone(), selection: selection.to_vec(), utility: utility.to_string(), framing, empty: labels.empty_section.as_str().to_string(), overlay: overlay.to_vec() }
    }
}

/// 🗃️ The prepared scene of each section window of one app instance.
pub type SceneSlots = semio_plugin::ScenePageSlots<SceneKey, semio_plugin::Canvas2dScene>;

/// 📐️ Builds the scene of the window and splits it into resource pages once.
#[allow(clippy::too_many_arguments)]
pub fn pages_over(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimSectionWindowConfig, selection: &[String], utility: &str, revision: u32, labels: &BimLabels, overlay: &[DslValue], window_id: &str) -> semio_plugin::UiAssemblyResult<semio_plugin::PreparedScenePages<semio_plugin::Canvas2dScene>> {
    semio_plugin::prepare_scene_pages(SURFACE_ID, scene_of(snapshot, inference, config, selection, utility, revision, labels, overlay), window_id)
}

/// 🚚️ Publishes the page `requests` ask for from the prepared scene of the window.
pub fn render_pages(pages: &semio_plugin::PreparedScenePages<semio_plugin::Canvas2dScene>, locale: semio_plugin::Locale, requests: &semio_plugin::WindowResourceRequests<'_>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    semio_plugin::scene_surface_from_pages(SURFACE_ID, semio_plugin::app::SurfaceKind::Canvas2d, pages, surface_name(locale), None, requests)
}

fn surface_name(locale: semio_plugin::Locale) -> &'static str {
    semio_plugin::surface_name(locale, "Section", "Schnitt")
}

/// 📏️ The largest overlay, in bytes, that travels beside the pages as its own lane; a larger one (a selection of most of the model) is paged with the drawing.
pub const OVERLAY_LANE_BYTES: usize = 64 * 1024;

/// 🎬️ The scene of the window: the static drawing as the layers lane, the highlight of the selection and the authoring overlay as the overlay lane above it.
#[allow(clippy::too_many_arguments)]
fn scene_of(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimSectionWindowConfig, selection: &[String], utility: &str, revision: u32, labels: &BimLabels, overlay: &[DslValue]) -> semio_plugin::Canvas2dScene {
    let drawing = active_view(snapshot, config).and_then(|view| inference.view_linework.get(&view));
    let filtered = drawing.map(|drawing| {
        let mut drawing = drawing.clone();
        let shown = Shown::of(snapshot, &config.hidden_elements, &config.isolated_elements);
        let visible = |id: &String| shown.element(id) && visible_in_options(inference, id, &config.selected_options, &config.workset_visibility);
        drawing.lines.regions.retain(|region| visible(&region.element));
        drawing.lines.polylines.retain(|line| visible(&line.element));
        drawing.lines.texts.retain(|text| visible(&text.element));
        drawing
    });
    let drawing = filtered.as_ref();
    let framing = drawing.filter(|_| !config.framed).and_then(|drawing| semio_s_artifact_bim_model_plan_linework::render::plan::canvas_bounds(&drawing.lines)).map(|bounds| semio_plugin::Canvas2dFraming { revision, bounds, padding: 48.0 });
    let mut records = records(drawing, utility, labels);
    let lit = drawing.map(|drawing| semio_s_artifact_bim_model_plan_linework::render::plan::highlight(&drawing.lines, selection, Medium::Screen)).unwrap_or_default();
    let lane = |marks: &[DslValue]| (!marks.is_empty()).then(|| semio_framework_pack_json::to_json_string(&marks.to_vec()));
    let mut over = lane(&[lit.as_slice(), overlay].concat());
    if over.as_ref().is_some_and(|text| text.len() > OVERLAY_LANE_BYTES) {
        records.extend(lit);
        over = lane(overlay);
        if over.as_ref().is_some_and(|text| text.len() > OVERLAY_LANE_BYTES) {
            records.extend(overlay.iter().cloned());
            over = None;
        }
    }
    let mut scene = semio_plugin::Canvas2dScene::base(config.viewport.x, config.viewport.y, config.viewport.zoom, semio_framework_pack_json::to_json_string(&records));
    scene.framing = framing;
    scene.overlay_layers_json = over;
    scene
}
//#endregion 🔖️Render


