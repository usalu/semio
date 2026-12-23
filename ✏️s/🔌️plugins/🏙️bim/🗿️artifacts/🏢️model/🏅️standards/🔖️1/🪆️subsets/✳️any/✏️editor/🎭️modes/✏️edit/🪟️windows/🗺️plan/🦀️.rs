//! 🗺️ BIM plan window: the architectural floor plan of one authored plan view on a `Canvas2d` surface. It paints the `view-linework` inference of the configured view (the plan of its storey cut at the height the view resolves) (cut walls as
//! poché, projections, hidden lines, openings, stairs, grid, space tags) as a static layer, draws the selection, the hover and the gesture marks in the canvas overlay lane above it, and answers a pointer press by picking the
//! topmost element under it. Nothing here computes geometry: a view without linework paints nothing.

#[path = "🎚️config/🦀️.rs"]
pub mod config;
#[path = "🔖️markers/🦀️.rs"]
pub mod markers;

use crate::editor::bim::kit::{element_extent, element_storey, levels_of, visible_in_options, Shown};
use semio_s_artifact_bim_model_interaction::editor::bim::interaction::BIM_ELEMENT_DOMAIN;
use crate::editor::bim::kit::{meta_record, text_record, Colour, Ink, Medium};
use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;
use semio_s_artifact_bim_model_plan_linework::render::plan::{canvas_point, plan_point};
use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::plan_linework::{PlanLinework, PlanVertex};
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::ViewKind;
use semio_framework_geometry::bulge::BulgeSeg;
use semio_framework_geometry::Point;
use semio_plugin::DslValue;
use semio_plugin::InteractionRef;
use semio_plugin::SurfaceKind;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = crate::editor::bim::utilities::window_kinds::PLAN;
pub const BODY_KEY: &str = "bim.edit.plan";
const SURFACE_ID: &str = "bim.edit.plan2d/plan";
/// 📏️ The chord tolerance, in metres, arcs are flattened to for the hover overlay and the pick.
const FLATTEN_TOLERANCE: f64 = semio_s_artifact_bim_model_plan_linework::render::plan::FLATTEN_TOLERANCE;
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::bim::create_bim_app`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: crate::editor::bim::utilities::initial(),
        id: WINDOW_KIND_ID.into(),
        label: BimLabels::localized(|labels| labels.window_plan),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::Canvas2d,
        icon_id: "layout-panel-top".into(),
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
/// 🗺️ Every plan and ceiling plan view of the model in browser order: by building, then the level of its storey, plans before ceiling plans, then name.
pub fn plan_views(snapshot: &ModelSnapshot) -> Vec<String> {
    let mut rows: Vec<(&String, i32, bool, &String, &String)> = snapshot
        .views
        .iter()
        .filter(|(_, view)| view.kind.is_plan())
        .filter_map(|(id, view)| semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::resolved(snapshot, view).storey.and_then(|storey| snapshot.storeys.get(&storey)).map(|storey| (&view.building, storey.level, view.kind == ViewKind::CeilingPlan, &view.name, id)))
        .collect();
    rows.sort();
    rows.into_iter().map(|row| row.4.clone()).collect()
}

/// 🗺️ The plan view a plan window shows: its configured one while it still is a plan or ceiling plan view, else the first one in browser order; none when the model has no plan view.
pub fn active_view(snapshot: &ModelSnapshot, config: &config::BimPlanWindowConfig) -> Option<String> {
    if snapshot.views.get(&config.view).is_some_and(|view| view.kind.is_plan() && semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::resolved(snapshot, view).storey.is_some_and(|storey| snapshot.storeys.contains_key(&storey))) {
        return Some(config.view.clone());
    }
    plan_views(snapshot).into_iter().next()
}

/// 🪜️ The storey a plan window cuts: the storey of its view, so every drawing tool places on it.
pub fn active_storey(snapshot: &ModelSnapshot, config: &config::BimPlanWindowConfig) -> Option<String> {
    active_view(snapshot, config).and_then(|id| snapshot.views.get(&id)).and_then(|view| semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::resolved(snapshot, view).storey)
}
//#endregion 🔖️View

//#region 🔖️Geometry
/// ➰️ The flattened points of a bulged vertex list, mirrored into the window's space; a closed list repeats no closing point.
fn flatten(vertices: &[PlanVertex], closed: bool) -> Vec<[f64; 2]> {
    let point = |vertex: &PlanVertex| Point { x: vertex.x, y: vertex.y };
    let Some(first) = vertices.first() else { return Vec::new() };
    let mut points = vec![point(first)];
    let edges = if closed { vertices.len() } else { vertices.len().saturating_sub(1) };
    for index in 0..edges {
        let (from, to) = (&vertices[index], &vertices[(index + 1) % vertices.len()]);
        BulgeSeg::new(point(from), point(to), from.bulge).flatten_into(FLATTEN_TOLERANCE, &mut points);
    }
    if closed && points.len() > 1 {
        points.pop();
    }
    points.iter().map(|p| canvas_point(p.x, p.y)).collect()
}

//#endregion 🔖️Geometry

//#region 🔖️Render
/// 🎨️ The static records of one plan in paint order: the utility meta record, then the shared layers, nothing marked.
pub fn records(plan: &PlanLinework, utility: &str) -> Vec<DslValue> {
    let mut records = vec![meta_record(utility)];
    records.extend(semio_s_artifact_bim_model_plan_linework::render::plan::layers(plan, &[], Medium::Screen));
    records
}

/// 🔦️ The records drawn over the static layer: the selected elements in the accent colour, then the outlines of a hovered element that is not selected.
pub fn highlights(plan: &PlanLinework, selection: &[String], hover: &[String]) -> Vec<DslValue> {
    let mut records = semio_s_artifact_bim_model_plan_linework::render::plan::highlight(plan, selection, Medium::Screen);
    records.extend(semio_s_artifact_bim_model_plan_linework::render::plan::hover_marks(plan, selection, hover, Medium::Screen));
    records
}

/// 🗺️ Renders the plan window: the configured storey's linework, or an empty surface when the model has no storey or no linework yet.
pub fn render(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimPlanWindowConfig, selection: &[String], hover: &[String], utility: &str, revision: u32, labels: &BimLabels, locale: semio_plugin::Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    render_over(snapshot, inference, config, selection, hover, utility, revision, labels, locale, &[])
}

/// 🗺️ [`render`] with the records of the authoring overlay (handles, snap markers, the gesture preview) painted last, over everything.
#[allow(clippy::too_many_arguments)]
pub fn render_over(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimPlanWindowConfig, selection: &[String], hover: &[String], utility: &str, revision: u32, labels: &BimLabels, locale: semio_plugin::Locale, overlay: &[DslValue]) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let layer = static_layer(snapshot, inference, config, utility, labels);
    compose(&layer, config, revision, locale, selection, hover, overlay)
}

/// 🔑️ Everything the static layer of a plan window depends on: the committed revision of the model, the view and options the window shows, the utility it arms and the language of its empty text. Selection, hover, preview and camera are no part of it: they reuse the layer.
#[derive(Clone, Debug, PartialEq)]
pub struct LayerKey {
    revision: [u8; 32],
    view: Option<String>,
    options: Vec<crate::editor::bim::kit::OptionSelection>,
    worksets: Vec<crate::editor::bim::kit::WorksetVisibility>,
    hidden: Vec<String>,
    isolated: Vec<String>,
    utility: String,
    locale: semio_plugin::Locale,
}

impl LayerKey {
    pub fn of(revision: [u8; 32], snapshot: &ModelSnapshot, config: &config::BimPlanWindowConfig, utility: &str, locale: semio_plugin::Locale) -> Self {
        Self { revision, view: active_view(snapshot, config), options: config.selected_options.clone(), worksets: config.workset_visibility.clone(), hidden: config.hidden_elements.clone(), isolated: config.isolated_elements.clone(), utility: utility.to_string(), locale }
    }
}

/// 🧊️ What of a plan window moves only with its [`LayerKey`]: the linework of the shown view as the JSON items of the canvas layers, the bounds the window frames on, and the filtered linework the highlights are drawn from.
#[derive(Clone, Debug, PartialEq)]
pub struct StaticLayer {
    items: String,
    bounds: Option<[f64; 4]>,
    linework: Option<PlanLinework>,
}

impl StaticLayer {
    /// 📏️ The bytes of the layer's JSON items.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

/// 👁️ Whether the window's hide and isolate lists, design options and worksets let element `id` be drawn.
pub fn lets_show<'a>(snapshot: &'a ModelSnapshot, config: &'a config::BimPlanWindowConfig) -> impl Fn(&str) -> bool + 'a {
    let shown = Shown::of(snapshot, &config.hidden_elements, &config.isolated_elements);
    move |id| shown.element(id) && visible_in_options(snapshot, id, &config.selected_options, &config.workset_visibility)
}

/// 🖍️ Whether the window shows element `id`, from the element's own data and without linework: the lists, then the storey, categories, phase and crop of the shown view.
pub fn shows<'a>(snapshot: &'a ModelSnapshot, config: &'a config::BimPlanWindowConfig) -> impl Fn(&str) -> bool + 'a {
    let listed = lets_show(snapshot, config);
    let view = active_view(snapshot, config).and_then(|id| snapshot.views.get(&id)).map(|view| semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::resolved(snapshot, view));
    let levels = levels_of(snapshot);
    move |id| {
        listed(id) && view.as_ref().is_none_or(|view| {
            element_storey(snapshot, id).is_none_or(|storey| view.storey.as_deref() == Some(storey.as_str()))
                && semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::view_linework::filters::view_admits(snapshot, view, id, semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::view_linework::filters::category_of_element(snapshot, id))
                && view.crop.is_none_or(|crop| element_extent(snapshot, &levels, id).is_none_or(|[x0, y0, x1, y1]| x0 <= crop.max.x && x1 >= crop.min.x && y0 <= crop.max.y && y1 >= crop.min.y))
        })
    }
}

/// 🧊️ Builds the [`StaticLayer`] of a plan window: the shown view's linework filtered by the window's options and the utility meta record.
pub fn static_layer(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimPlanWindowConfig, utility: &str, labels: &BimLabels) -> StaticLayer {
    let view = active_view(snapshot, config);
    let linework = view.as_ref().and_then(|view| inference.view_linework.get(view)).map(|drawing| {
        let mut lines = drawing.lines.clone();
        let visible = lets_show(snapshot, config);
        lines.regions.retain(|region| visible(&region.element));
        lines.polylines.retain(|line| visible(&line.element));
        lines.texts.retain(|text| visible(&text.element));
        lines
    });
    let mut records = linework.as_ref().map_or_else(|| vec![meta_record(utility)], |plan| records(plan, utility));
    if view.is_none() {
        records.push(text_record("empty", (0.0, 0.0), labels.empty_plan.as_str(), semio_s_artifact_bim_model_plan_linework::render::plan::TEXT_SIZE * 2.0, Colour::Ink(Ink::Muted, 1.0)));
    }
    let bounds = linework.as_ref().and_then(semio_s_artifact_bim_model_plan_linework::render::plan::canvas_bounds);
    StaticLayer { items: items_of(&records), bounds, linework }
}

/// 🪟️ Publishes the plan window: the cached `layer` as the layers lane, and the highlights of `selection` and `hover` with the `overlay` records as the overlay lane above it, framed on the layer's bounds until the author has navigated. The layers lane stays byte for byte the same while the layer does.
pub fn compose(layer: &StaticLayer, config: &config::BimPlanWindowConfig, revision: u32, locale: semio_plugin::Locale, selection: &[String], hover: &[String], overlay: &[DslValue]) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let framing = layer.bounds.filter(|_| !config.framed).map(|bounds| semio_plugin::Canvas2dFraming { revision, bounds, padding: 48.0 });
    let mut marks = layer.linework.as_ref().map(|plan| highlights(plan, selection, hover)).unwrap_or_default();
    marks.extend(overlay.iter().cloned());
    let mut scene = semio_plugin::Canvas2dScene::base(config.viewport.x, config.viewport.y, config.viewport.zoom, format!("[{}]", layer.items));
    scene.framing = framing;
    scene.overlay_layers_json = (!marks.is_empty()).then(|| format!("[{}]", items_of(&marks)));
    semio_plugin::scene_surface(SURFACE_ID, semio_plugin::app::SurfaceKind::Canvas2d, &scene, semio_plugin::surface_name(locale, "Floor plan", "Grundriss"), None)
}

/// 🧾️ The JSON items of `records` without their enclosing brackets.
fn items_of(records: &[DslValue]) -> String {
    records.iter().map(semio_framework_pack_json::to_json_string).collect::<Vec<_>>().join(",")
}
//#endregion 🔖️Render

//#region 🔖️Pick
/// 🖱️ Converts a canvas pixel to the plan's model coordinates (the exact inverse of the host's `screenToWorldLogical`, then the mirror).
pub fn pixel_to_model(viewport: &store::Viewport2d, x: f64, y: f64, width: f64, height: f64) -> (f64, f64) {
    let zoom = viewport.zoom.max(0.01);
    ((x - width * 0.5) / zoom + viewport.x, -((y - height * 0.5) / zoom + viewport.y))
}

fn distance_to_segment(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let length_squared = dx * dx + dy * dy;
    let t = if length_squared == 0.0 { 0.0 } else { (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / length_squared).clamp(0.0, 1.0) };
    ((p[0] - (a[0] + t * dx)).powi(2) + (p[1] - (a[1] + t * dy)).powi(2)).sqrt()
}

fn inside(ring: &[[f64; 2]], p: [f64; 2]) -> bool {
    let mut crossings = false;
    for index in 0..ring.len() {
        let (a, b) = (ring[index], ring[(index + 1) % ring.len()]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
            crossings = !crossings;
        }
    }
    crossings
}

/// 🎯️ The element of `plan` under the model point `at` within `tolerance` metres: a cut region containing it wins, else the nearest stroked line.
pub fn pick(plan: &PlanLinework, at: (f64, f64), tolerance: f64) -> Option<String> {
    let p = [at.0, at.1];
    let model = |vertices: &[PlanVertex], closed: bool| flatten(vertices, closed).into_iter().map(|[x, y]| plan_point(x, y)).collect::<Vec<_>>();
    let hit = plan.regions.iter().find(|region| {
        let ring = model(&region.outer, true);
        inside(&ring, p) && !region.holes.iter().any(|hole| inside(&model(hole, true), p))
    });
    if let Some(region) = hit {
        return Some(region.element.clone());
    }
    plan.polylines
        .iter()
        .filter(|line| !line.element.is_empty())
        .filter_map(|line| {
            let points = model(&line.vertices, line.closed);
            let edges = if line.closed { points.len() } else { points.len().saturating_sub(1) };
            let nearest = (0..edges).map(|index| distance_to_segment(p, points[index], points[(index + 1) % points.len()])).fold(f64::INFINITY, f64::min);
            (nearest <= tolerance).then(|| (nearest, line.element.clone()))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, element)| element)
}

/// 🗂️ The pick of one plan built once: every cut region and every stroked line flattened to model points and placed in a spatial grid, so a pointer move tests the few elements near it instead of flattening the whole plan. Answers exactly
/// what [`pick`] answers (the first cut region containing the point, else the nearest line, the earlier of equals).
pub struct PlanPick {
    regions: Vec<PickRegion>,
    region_grid: semio_framework_geometry::spatial_grid::SpatialGrid,
    lines: Vec<PickLine>,
    line_grid: semio_framework_geometry::spatial_grid::SpatialGrid,
}

struct PickRegion {
    element: String,
    outer: Vec<[f64; 2]>,
    holes: Vec<Vec<[f64; 2]>>,
}

struct PickLine {
    element: String,
    points: Vec<[f64; 2]>,
    closed: bool,
}

fn ring_bounds(ring: &[[f64; 2]]) -> semio_framework_geometry::Rect {
    let seed = ring.first().copied().unwrap_or([0.0, 0.0]);
    let (low, high) = ring.iter().fold((seed, seed), |(low, high), p| ([low[0].min(p[0]), low[1].min(p[1])], [high[0].max(p[0]), high[1].max(p[1])]));
    semio_framework_geometry::Rect::new(low[0], low[1], high[0], high[1])
}

impl PlanPick {
    /// 🏗️ Builds the pick of `plan`.
    pub fn of(plan: &PlanLinework) -> Self {
        let model = |vertices: &[PlanVertex], closed: bool| flatten(vertices, closed).into_iter().map(|[x, y]| plan_point(x, y)).collect::<Vec<_>>();
        let regions: Vec<PickRegion> = plan.regions.iter().map(|region| PickRegion { element: region.element.clone(), outer: model(&region.outer, true), holes: region.holes.iter().map(|hole| model(hole, true)).collect() }).collect();
        let lines: Vec<PickLine> = plan.polylines.iter().filter(|line| !line.element.is_empty()).map(|line| PickLine { element: line.element.clone(), points: model(&line.vertices, line.closed), closed: line.closed }).collect();
        let region_grid = semio_framework_geometry::spatial_grid::SpatialGrid::build(regions.iter().map(|region| ring_bounds(&region.outer)).collect(), None);
        let line_grid = semio_framework_geometry::spatial_grid::SpatialGrid::build(lines.iter().map(|line| ring_bounds(&line.points)).collect(), None);
        Self { regions, region_grid, lines, line_grid }
    }

    /// 🎯️ The element under the model point `at` within `tolerance` metres, with what the query cost.
    pub fn at(&self, at: (f64, f64), tolerance: f64) -> (Option<String>, semio_framework_geometry::spatial_grid::QueryCost) {
        let p = [at.0, at.1];
        let mut first: Option<u32> = None;
        let mut cost = self.region_grid.query(semio_framework_geometry::Rect::new(p[0], p[1], p[0], p[1]), |index| {
            let region = &self.regions[index as usize];
            if first.is_none_or(|held| index < held) && inside(&region.outer, p) && !region.holes.iter().any(|hole| inside(hole, p)) {
                first = Some(index);
            }
        });
        if let Some(index) = first {
            return (Some(self.regions[index as usize].element.clone()), cost);
        }
        let mut best: Option<(f64, u32)> = None;
        let window = semio_framework_geometry::Rect::new(p[0] - tolerance, p[1] - tolerance, p[0] + tolerance, p[1] + tolerance);
        let lines = self.line_grid.query(window, |index| {
            let line = &self.lines[index as usize];
            let edges = if line.closed { line.points.len() } else { line.points.len().saturating_sub(1) };
            let nearest = (0..edges).map(|edge| distance_to_segment(p, line.points[edge], line.points[(edge + 1) % line.points.len()])).fold(f64::INFINITY, f64::min);
            if nearest <= tolerance && best.is_none_or(|(held, at)| nearest.total_cmp(&held).then(index.cmp(&at)).is_lt()) {
                best = Some((nearest, index));
            }
        });
        cost.visited += lines.visited;
        cost.reported += lines.reported;
        (best.map(|(_, index)| self.lines[index as usize].element.clone()), cost)
    }
}
//#endregion 🔖️Pick


