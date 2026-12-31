//! 📐️ BIM section window: one authored section or elevation view on a `Canvas2d` surface. It paints the `view-linework` inference of the configured view: the poché of the solids the plane cuts, what lies behind the
//! plane with its hidden lines removed, and the storey levels as datum lines. The drawing is in the coordinates of the view, `u` running to the right along the plane and the elevation above the building datum running up, and
//! the selection and the hover are highlighted by element id in the canvas overlay lane above the unchanged drawing; what a pointer hits is answered by [`pick`]. Nothing here computes geometry: a view without linework paints nothing, and the plane itself is authored in the view, never in this window.

#[path = "🎚️config/🦀️.rs"]
pub mod config;
#[path = "🎯️pick/🦀️.rs"]
pub mod pick;

use semio_s_artifact_bim_model_interaction::editor::bim::interaction::BIM_ELEMENT_DOMAIN;
use crate::editor::bim::kit::{element_extent, element_heights, element_storey, levels_of, visible_in_options, Shown, meta_record, empty_record, Medium};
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
    let mut rows: Vec<(&String, bool, &String, &String)> = snapshot.views.iter().filter(|(_, view)| view.kind.is_vertical() && semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::resolved(snapshot, view).plane.is_some()).map(|(id, view)| (&view.building, view.kind == semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::ViewKind::Elevation, &view.name, id)).collect();
    rows.sort();
    rows.into_iter().map(|row| row.3.clone()).collect()
}

/// 📐️ The view a section window shows: its configured one while it still is a section or elevation, else the first one in browser order; none when the model has no such view.
pub fn active_view(snapshot: &ModelSnapshot, config: &config::BimSectionWindowConfig) -> Option<String> {
    if snapshot.views.get(&config.view).is_some_and(|view| view.kind.is_vertical() && semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::resolved(snapshot, view).plane.is_some()) {
        return Some(config.view.clone());
    }
    vertical_views(snapshot).into_iter().next()
}

/// 📐️ The plane of the view a section window shows.
pub fn plane_of(snapshot: &ModelSnapshot, config: &config::BimSectionWindowConfig) -> Option<ViewPlane> {
    active_view(snapshot, config).and_then(|id| snapshot.views.get(&id)).and_then(|view| semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::resolved(snapshot, view).plane)
}
//#endregion 🔖️View

//#region 🔖️Render
/// 🎨️ The static records of the section: the utility meta record, then the layers of the view's drawing, nothing marked.
pub fn records(drawing: Option<&semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::view_linework::ViewLinework>, utility: &str, labels: &BimLabels) -> Vec<DslValue> {
    let mut records = vec![meta_record(utility)];
    match drawing {
        Some(drawing) => records.extend(semio_s_artifact_bim_model_plan_linework::render::plan::layers(&drawing.lines, &[], Medium::Screen)),
        None => records.push(empty_record(labels.empty_section.as_str(), Vec::new())),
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

/// 👓️ The drawing of the shown view as the window's hide and isolate lists, design options and worksets let it be drawn: what an edit must change for the unselected scene to change.
pub fn shown_drawing(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimSectionWindowConfig) -> Option<semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::view_linework::ViewLinework> {
    active_view(snapshot, config).and_then(|view| inference.view_linework.get(&view)).map(|drawing| {
        let mut drawing = drawing.clone();
        let visible = lets_show(snapshot, config);
        drawing.lines.regions.retain(|region| visible(&region.element));
        drawing.lines.polylines.retain(|line| visible(&line.element));
        drawing.lines.texts.retain(|text| visible(&text.element));
        drawing
    })
}

/// 🎬️ The scene of the window: the static drawing as the layers lane, the highlight of the selection and the authoring overlay as the overlay lane above it.
#[allow(clippy::too_many_arguments)]
fn scene_of(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimSectionWindowConfig, selection: &[String], utility: &str, revision: u32, labels: &BimLabels, overlay: &[DslValue]) -> semio_plugin::Canvas2dScene {
    let filtered = shown_drawing(snapshot, inference, config);
    let drawing = filtered.as_ref();
    let framing = drawing.filter(|_| !config.framed).and_then(|drawing| semio_s_artifact_bim_model_plan_linework::render::plan::canvas_bounds(&drawing.lines)).map(|bounds| semio_plugin::Canvas2dFraming { revision, bounds, padding: 48.0 });
    let mut records = records(drawing, utility, labels);
    let mut lit = drawing.map(|drawing| semio_s_artifact_bim_model_plan_linework::render::plan::highlight(&drawing.lines, selection, Medium::Screen)).unwrap_or_default();
    if !selection.is_empty() {
        lit.extend(unlined_lines(snapshot, inference, config, selection).map(|lines| semio_s_artifact_bim_model_plan_linework::render::plan::highlight(&lines, selection, Medium::Screen)).unwrap_or_default());
    }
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

/// 🫥️ The openings and rooms the window can pick although the drawing has no shape of them, as linework to highlight.
fn unlined_lines(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimSectionWindowConfig, elements: &[String]) -> Option<semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::plan_linework::PlanLinework> {
    let view = active_view(snapshot, config)?;
    let drawing = &inference.view_linework.get(&view)?.lines;
    let unlined = pick::unlined_for(snapshot, inference, &view, drawing, elements);
    let visible = lets_show(snapshot, config);
    let regions = unlined.holes.into_iter().map(|hole| hole.region).chain(unlined.rooms).filter(|region| visible(&region.element)).collect();
    Some(semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::plan_linework::PlanLinework { storey: String::new(), cut_height: 0.0, cut_elevation: drawing.cut_elevation, regions, polylines: Vec::new(), texts: Vec::new(), bounds: drawing.bounds })
}

/// 👁️ Whether the window's hide and isolate lists, design options and worksets let element `id` be drawn.
pub fn lets_show<'a>(snapshot: &'a ModelSnapshot, config: &'a config::BimSectionWindowConfig) -> impl Fn(&str) -> bool + 'a {
    let shown = Shown::of(snapshot, &config.hidden_elements, &config.isolated_elements);
    move |id| shown.element(id) && visible_in_options(snapshot, id, &config.selected_options, &config.workset_visibility)
}

/// 🖍️ Whether the window shows element `id`, from the element's own data and without linework: the lists, then the categories and phase of the shown view and whether the element reaches into its building, depth and crop.
pub fn shows<'a>(snapshot: &'a ModelSnapshot, config: &'a config::BimSectionWindowConfig) -> impl Fn(&str) -> bool + 'a {
    let listed = lets_show(snapshot, config);
    let view = active_view(snapshot, config).and_then(|id| snapshot.views.get(&id)).map(|view| semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::resolved(snapshot, view));
    let frame = view.as_ref().and_then(|view| view.plane.as_ref()).and_then(semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::inferences::view_linework::frame::Frame::of);
    let levels = levels_of(snapshot);
    move |id| {
        listed(id) && view.as_ref().zip(frame.as_ref()).is_none_or(|(view, frame)| {
            let unbuilt = snapshot.grids.contains_key(id) || view.kind != semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::ViewKind::Section && snapshot.spaces.contains_key(id);
            if unbuilt || !semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::view_linework::filters::view_admits(snapshot, view, id, semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::view_linework::filters::category_of_element(snapshot, id)) {
                return false;
            }
            if element_storey(snapshot, id).and_then(|storey| snapshot.storeys.get(&storey)).is_some_and(|storey| storey.building != view.building) {
                return false;
            }
            let (Some([x0, y0, x1, y1]), Some((base, top))) = (element_extent(snapshot, &levels, id), element_heights(snapshot, &levels, id)) else { return true };
            let bounds = semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::inferences::element_solids::SolidBounds { min: semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::inferences::element_solids::SolidPoint { x: x0, y: y0, z: base }, max: semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::inferences::element_solids::SolidPoint { x: x1, y: y1, z: top } };
            let (u0, u1, _, _) = frame.ranges(&bounds);
            frame.sees(&bounds, view.depth) && view.crop.is_none_or(|crop| u0 <= crop.max.x && u1 >= crop.min.x && base <= crop.max.y && top >= crop.min.y)
        })
    }
}

/// 🫳️ The marks of the hovered elements that are not selected, painted with the overlay of the window.
pub fn hover_records(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimSectionWindowConfig, selection: &[String], hover: &[String]) -> Vec<DslValue> {
    let Some(view) = active_view(snapshot, config).filter(|_| !hover.is_empty()) else { return Vec::new() };
    let Some(drawing) = inference.view_linework.get(&view) else { return Vec::new() };
    let visible = lets_show(snapshot, config);
    let hover: Vec<String> = hover.iter().filter(|id| visible(id)).cloned().collect();
    let mut marks = semio_s_artifact_bim_model_plan_linework::render::plan::hover_marks(&drawing.lines, selection, &hover, Medium::Screen);
    marks.extend(unlined_lines(snapshot, inference, config, &hover).map(|lines| semio_s_artifact_bim_model_plan_linework::render::plan::hover_marks(&lines, selection, &hover, Medium::Screen)).unwrap_or_default());
    marks
}
//#endregion 🔖️Render


