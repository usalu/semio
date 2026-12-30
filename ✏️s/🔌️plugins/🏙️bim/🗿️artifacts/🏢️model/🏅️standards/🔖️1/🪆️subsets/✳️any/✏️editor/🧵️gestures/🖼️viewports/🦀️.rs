//! 🖼️ The sheet tools, in paper millimetres (y downward): `Arrange` is the select tool of the sheet window and `Place` the place view tool.
//!
//! * **Arrange.** A press on a viewport window selects it (shift adds, ctrl or meta subtracts, both invert) and a drag moves it to the whole millimetre (`set-viewport` position; shift moves it in tenths). A press on the handle at the bottom right corner of a selected viewport
//!   and a drag scales it: the window follows the pointer and the scale jumps to the nearest standard scale (1:50, 1:75, 1:100, 1:125, 1:150, 1:200, ...), written as `set-viewport` scale. A press on nothing clears the selection. Nothing is written for a press
//!   that did not travel.
//! * **Place.** A click puts the selected view, the shown plan, or the next available view on the sheet with its top left corner at the click, rounded to the millimetre, at the scale of the view (`create-viewport`), and selects it.
//!
//! Both read the sheet layout for their paper coordinates. Place also shows the source view drawing inside the frame before the click.

use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::Modifiers;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::{dist, point2, P};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::{Pointer, Step, Surface, Tool, ToolContext, ToolEvent, PICK_PIXELS};
use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::{Mark, Preview, Style};
use semio_s_artifact_bim_model_entities::editor::bim::entities::sheets::{default_view, scale_of, working_plan_view};
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::sheet;
use semio_s_artifact_bim_model_mut_any_146::standards::v1::subsets::any::schema::mutations::create_viewport::CreateViewport;
use semio_s_artifact_bim_model_mut_any_37::standards::v1::subsets::any::schema::mutations::set_viewport::SetViewport;
use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::sheet_layout::windows::{place, WINDOW_PADDING};
use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::sheet_layout::{PaperRect, PlacedViewport, SheetLayout};
use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::{plan_linework::{PlanLinework, PlanVertex}, view_linework::ViewLinework};
use semio_framework_geometry::{Point, bulge::BulgeSeg};
use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::view_linework::clip::{Rect, clip_segment};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{view_is_drawn, Viewport};
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{TableFrame, ViewKind};
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;

/// 🚫️ The model has no view the tool could put on the sheet.
pub const VIEW_MISSING: &str = "bim.create.view-missing";
/// 🖱️ How many pixels a press must travel before a drag counts.
const DRAG_PIXELS: f64 = 4.0;
/// 📏️ The standard drawing scales a scaled viewport jumps to.
pub const SERIES: [u32; 15] = [1, 2, 5, 10, 20, 25, 50, 75, 100, 125, 150, 200, 250, 500, 1000];

fn gap(scale: u32, wanted: f64) -> f64 {
    (f64::from(scale).ln() - wanted.max(1.0).ln()).abs()
}

/// 📏️ The standard scale nearest to `wanted`, on the logarithmic scale a drawing scale is read on.
pub fn nearest_scale(wanted: f64) -> u32 {
    SERIES.iter().copied().min_by(|a, b| gap(*a, wanted).total_cmp(&gap(*b, wanted))).unwrap_or(100)
}

fn snapped(point: P, fine: bool) -> P {
    let per_millimetre = if fine { 10.0 } else { 1.0 };
    [(point[0] * per_millimetre).round() / per_millimetre, (point[1] * per_millimetre).round() / per_millimetre]
}

pub fn layout<'a>(ctx: &'a ToolContext<'_>) -> Option<&'a SheetLayout> {
    let Surface::Sheet { sheet } = &ctx.surface else { return None };
    ctx.inference.sheet_layouts.get(sheet)
}

fn corners(rect: &PaperRect) -> [P; 4] {
    [[rect.x, rect.y], [rect.right(), rect.y], [rect.right(), rect.bottom()], [rect.x, rect.bottom()]]
}

fn shown(value: f64) -> String {
    format!("{}", (value * 10.0).round() / 10.0)
}

pub fn set(id: &str) -> SetViewport {
    SetViewport { id: id.to_string(), sheet: None, view: None, position: None, scale: None, crop: None, label: None, table: None }
}

/// 🪟️ The window the viewport `id` would have at `position` and `scale` (each when given, else its own).
fn recompute(ctx: &ToolContext<'_>, id: &str, position: Option<P>, scale: Option<u32>) -> Option<PlacedViewport> {
    let row = ctx.snapshot.viewports.get(id)?;
    if row.table.is_some() {
        let mut placed = layout(ctx)?.viewports.iter().find(|placed| placed.viewport == id)?.clone();
        if let Some([x, y]) = position {
            (placed.window.x, placed.window.y) = (x, y);
        }
        return Some(placed);
    }
    let view = ctx.snapshot.views.get(&row.view)?;
    let edited = Viewport { position: position.map_or(row.position, point2), scale: scale.unwrap_or(row.scale), ..row.clone() };
    Some(place(id, &edited, view, ctx.inference.view_linework.get(&row.view)))
}

fn ghost(placed: &PlacedViewport, text: String) -> Preview {
    Preview::of(vec![Mark::path(&corners(&placed.window), true, Style::Ghost), Mark::label([placed.window.x, placed.window.y - 1.0], text)])
}

fn viewport_preview_path(placed: &PlacedViewport, vertices: &[PlanVertex], closed: bool, budget: usize, projection_budget: &mut usize) -> Option<Vec<P>> {
    let budget = budget.min(*projection_budget);
    let count = vertices.len();
    let end = usize::from(!closed);
    if count < 3 - end || count > budget {
        return None;
    }
    let project = |point: Point| {
        let (x, y) = placed.map.point(&placed.window, point.x, point.y);
        [x, y]
    };
    let mut path = Vec::with_capacity(count);
    for (from, to) in vertices.iter().zip(vertices.iter().cycle().skip(1)).take(count - end) {
        let segment = BulgeSeg::new(Point::new(from.x, from.y), Point::new(to.x, to.y), from.bulge);
        let steps = (segment.sweep().abs() / (std::f64::consts::PI / 12.0)).ceil().max(1.0) as usize;
        if path.len() + steps + end > budget {
            return None;
        }
        *projection_budget -= steps;
        path.extend((0..steps).map(|step| project(segment.point_at(step as f64 / steps as f64))));
    }
    if let Some(last) = vertices.last().filter(|_| !closed) {
        *projection_budget -= 1;
        path.push(project(Point::new(last.x, last.y)));
    }
    path.iter().flatten().all(|coordinate| coordinate.is_finite()).then_some(path)
}

const VIEWPORT_PREVIEW_PATHS: usize = 256;
const VIEWPORT_PREVIEW_POINTS: usize = 4096;
const VIEWPORT_PREVIEW_PROJECTIONS: usize = VIEWPORT_PREVIEW_POINTS * 2;

fn append_viewport_preview_path(preview: &mut Preview, path: &[P], closed: bool, frame: &Rect, budget: &mut usize) {
    let mut emit = |points: &[P], closed| {
        if points.len() >= 2 && points.len() <= *budget && preview.marks.len() < VIEWPORT_PREVIEW_PATHS + 2 {
            preview.marks.push(Mark::path(points, closed, Style::Ghost));
            *budget -= points.len();
        }
    };
    if path.iter().all(|point| frame.contains(*point)) {
        emit(path, closed);
        return;
    }
    let mut part = Vec::new();
    let count = path.len() - usize::from(!closed);
    for (&from, &to) in path.iter().zip(path.iter().cycle().skip(1)).take(count) {
        let segment = clip_segment(from, to, frame).filter(|(a, b)| a != b);
        if let Some((a, b)) = segment {
            if part.last().is_none_or(|last| dist(*last, a) > 1e-8) {
                emit(&part, false);
                part.clear();
                part.push(a);
            }
            part.push(b);
        } else {
            emit(&part, false);
            part.clear();
        }
    }
    emit(&part, false);
}

fn drawing_ghost(placed: &PlacedViewport, drawing: Option<&ViewLinework>, label: String) -> Preview {
    let mut preview = ghost(placed, label);
    let frame = Rect { x0: placed.window.x, y0: placed.window.y, x1: placed.window.right(), y1: placed.window.bottom() };
    let Some(drawing) = drawing else { return preview };
    let lines: &PlanLinework = drawing.at(placed.scale);
    let outlines = lines.regions.iter().flat_map(|region| {
        std::iter::once((region.outer.as_slice(), true)).chain(region.holes.iter().map(|hole| (hole.as_slice(), true)))
    });
    let strokes = lines.polylines.iter().map(|stroke| (stroke.vertices.as_slice(), stroke.closed));
    let (near, other): (Vec<_>, Vec<_>) = outlines.chain(strokes).take(VIEWPORT_PREVIEW_PATHS).partition(|(vertices, _)| {
        vertices.first().is_some_and(|vertex| {
            let (x, y) = placed.map.point(&placed.window, vertex.x, vertex.y);
            frame.contains([x, y])
        })
    });
    let mut budget = VIEWPORT_PREVIEW_POINTS;
    let mut projection_budget = VIEWPORT_PREVIEW_PROJECTIONS;
    for (vertices, closed) in near.into_iter().chain(other) {
        if budget < 2 || projection_budget < 2 || preview.marks.len() >= VIEWPORT_PREVIEW_PATHS + 2 {
            break;
        }
        if let Some(path) = viewport_preview_path(placed, vertices, closed, budget, &mut projection_budget) {
            append_viewport_preview_path(&mut preview, &path, closed, &frame, &mut budget);
        }
    }
    for text in lines.texts.iter().take(32) {
        let label = if text.label.is_empty() { &text.detail } else { &text.label };
        let (x, y) = placed.map.point(&placed.window, text.x, text.y);
        if !label.is_empty() && frame.contains([x, y]) {
            preview.marks.push(Mark::label([x, y], label.chars().take(80).collect::<String>()));
        }
    }
    preview
}

fn arranged_ghost(ctx: &ToolContext<'_>, id: &str, position: Option<P>, scale: Option<u32>, label: String) -> Preview {
    let Some(placed) = recompute(ctx, id, position, scale) else { return Preview::default() };
    let drawing = placed.drawn_view().and_then(|view| ctx.inference.view_linework.get(view));
    drawing_ghost(&placed, drawing, label)
}

/// 🔧️ The scale handles of the selected viewports of a sheet: a dot on the bottom right corner of each window.
pub fn handles(layout: &SheetLayout, selected: &[String]) -> Vec<Mark> {
    layout.viewports.iter().filter(|placed| placed.table.is_none() && selected.contains(&placed.viewport)).map(|placed| Mark::dot(semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::sheet::handle_of(&placed.window), Style::Handle)).collect()
}

//#region 🔖️Arrange
#[derive(Clone, Debug, Default, PartialEq)]
enum Drag {
    #[default]
    Idle,
    Move { id: String, origin: P, grab: P, to: P, travelled: bool },
    Scale { id: String, window: PaperRect, pad: f64, scale: u32, to: u32, origin: P, travelled: bool },
}

/// 🖱️ What a context menu opened at `pointer` selects first on a sheet: the viewport a left click picks there, nothing on a selected one, on its scale handle or on the bare paper.
pub fn context_pick(ctx: &ToolContext<'_>, pointer: &Pointer) -> Step {
    let Some(layout) = layout(ctx) else { return Step::default() };
    let reach = pointer.tolerance * PICK_PIXELS;
    if layout.viewports.iter().any(|placed| placed.table.is_none() && ctx.selected.contains(&placed.viewport) && dist(sheet::handle_of(&placed.window), pointer.at) <= reach) {
        return Step::default();
    }
    match sheet::pick(layout, pointer.at, 0.0) {
        Some(placed) if !ctx.selected.contains(&placed.viewport) => Step::select(vec![("viewport".to_string(), placed.viewport.clone())], "replace"),
        _ => Step::default(),
    }
}

/// 🖱️ The select tool of the sheet window: pick, move and scale viewports.
#[derive(Default)]
pub struct Arrange {
    drag: Drag,
}

impl Arrange {
    fn press(&mut self, ctx: &ToolContext<'_>, pointer: &Pointer) -> Step {
        let Some(layout) = layout(ctx) else { return Step::default() };
        let reach = pointer.tolerance * PICK_PIXELS;
        let merge = pointer.modifiers.merge();
        let handle = layout.viewports.iter().filter(|placed| placed.table.is_none() && ctx.selected.contains(&placed.viewport)).find(|placed| dist(semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::sheet::handle_of(&placed.window), pointer.at) <= reach);
        if let Some(placed) = handle {
            let pad = if placed.cropped { 0.0 } else { 2.0 * WINDOW_PADDING };
            self.drag = Drag::Scale { id: placed.viewport.clone(), window: placed.window, pad, scale: placed.scale, to: placed.scale, origin: pointer.at, travelled: false };
            return Step::default();
        }
        match semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::sheet::pick(layout, pointer.at, 0.0) {
            Some(placed) => {
                self.drag = Drag::Move { id: placed.viewport.clone(), origin: pointer.at, grab: [pointer.at[0] - placed.window.x, pointer.at[1] - placed.window.y], to: [placed.window.x, placed.window.y], travelled: false };
                Step::select(vec![("viewport".to_string(), placed.viewport.clone())], merge)
            }
            None if merge == "replace" => Step::select(Vec::new(), "replace"),
            None => Step::default(),
        }
    }

    fn follow(&mut self, pointer: &Pointer) {
        match &mut self.drag {
            Drag::Move { origin, grab, to, travelled, .. } => {
                *travelled = dist(*origin, pointer.at) >= DRAG_PIXELS * pointer.tolerance;
                *to = snapped([pointer.at[0] - grab[0], pointer.at[1] - grab[1]], pointer.modifiers.shift);
            }
            Drag::Scale { window, pad, scale, to, origin, travelled, .. } => {
                *travelled = (pointer.at[0] - origin[0]).abs() >= DRAG_PIXELS * pointer.tolerance;
                let old = (window.width - *pad).max(1.0);
                let new = (old + pointer.at[0] - origin[0]).max(1.0);
                *to = nearest_scale(f64::from(*scale) * old / new);
            }
            Drag::Idle => {}
        }
    }

    fn release(&mut self, ctx: &ToolContext<'_>, pointer: &Pointer) -> Step {
        self.follow(pointer);
        match std::mem::take(&mut self.drag) {
            Drag::Move { id, to, travelled: true, .. } => {
                let Some(row) = ctx.snapshot.viewports.get(&id) else { return Step::default() };
                if (row.position.x - to[0]).abs() < 1e-9 && (row.position.y - to[1]).abs() < 1e-9 {
                    return Step::default();
                }
                Step::write(ctx, ModelMutation::SetViewport(SetViewport { position: Some(point2(to)), ..set(&id) }))
            }
            Drag::Scale { id, scale, to, travelled: true, .. } if to != scale => Step::write(ctx, ModelMutation::SetViewport(SetViewport { scale: Some(to), ..set(&id) })),
            _ => Step::default(),
        }
    }
}

impl Tool for Arrange {
    fn event(&mut self, ctx: &mut ToolContext<'_>, event: &ToolEvent) -> Step {
        match event {
            ToolEvent::Down(pointer) => self.press(ctx, pointer),
            ToolEvent::Move(pointer) => {
                self.follow(pointer);
                Step::default()
            }
            ToolEvent::Up(pointer) => self.release(ctx, pointer),
            ToolEvent::Escape | ToolEvent::Lost => {
                self.drag = Drag::Idle;
                Step::default()
            }
            ToolEvent::Double(pointer) => super::text::under(ctx, pointer.at, pointer.tolerance).map_or_else(Step::default, |(element, at)| super::text::open(ctx, &element, at)),
            ToolEvent::Finish => Step::default(),
        }
    }

    fn preview(&self, ctx: &ToolContext<'_>) -> Preview {
        match &self.drag {
            Drag::Move { id, to, travelled: true, .. } => arranged_ghost(ctx, id, Some(*to), None, format!("{}, {}", shown(to[0]), shown(to[1]))),
            Drag::Scale { id, to, scale, travelled: true, .. } if to != scale => arranged_ghost(ctx, id, None, Some(*to), format!("1:{to}")),
            _ => Preview::default(),
        }
    }
}
//#endregion 🔖️Arrange

//#region 🔖️Place
/// 🖼️ The place view tool: a click puts the selected view or schedule on the sheet. A schedule is a library entry, so its pick comes with the library selection.
#[derive(Default)]
pub struct Place {
    hover: Option<P>,
}

impl Place {
    fn target(ctx: &ToolContext<'_>) -> Option<(String, String)> {
        let Surface::Sheet { sheet } = &ctx.surface else { return None };
        let viewed = ctx.selected.iter().find(|id| ctx.snapshot.schedules.contains_key(*id) || ctx.snapshot.views.get(*id).is_some_and(|view| view_is_drawn(view.kind)));
        let chosen = viewed.or_else(|| ctx.library.iter().find(|id| ctx.snapshot.schedules.contains_key(*id))).cloned();
        chosen.or_else(|| {
            let shown = ctx.on_view.as_deref().filter(|id| {
                ctx.snapshot.views.get(*id).is_some_and(|view| matches!(view.kind, ViewKind::Plan | ViewKind::CeilingPlan))
            });
            match shown {
                Some(view) => default_view(ctx.snapshot, sheet, Some(view)),
                None => default_view(ctx.snapshot, sheet, working_plan_view(ctx.snapshot, ctx.working).as_deref()),
            }
        }).map(|view| (sheet.clone(), view))
    }

    fn viewport(ctx: &ToolContext<'_>, sheet: &str, source: &str, at: P) -> Viewport {
        let standard = Viewport::standard(sheet, source, point2(at));
        if ctx.snapshot.schedules.contains_key(source) {
            Viewport { table: Some(TableFrame::standard()), ..standard }
        } else {
            Viewport { scale: scale_of(ctx.snapshot, source), ..standard }
        }
    }
}

impl Tool for Place {
    fn event(&mut self, ctx: &mut ToolContext<'_>, event: &ToolEvent) -> Step {
        match event {
            ToolEvent::Move(pointer) => {
                self.hover = Some(pointer.at);
                Step::default()
            }
            ToolEvent::Down(pointer) => {
                let Some((sheet, view)) = Self::target(ctx) else { return Step::refuse(VIEW_MISSING) };
                let at = snapped(pointer.at, false);
                let id = ctx.mint("viewport");
                let viewport = Self::viewport(ctx, &sheet, &view, at);
                Step::write(ctx, ModelMutation::CreateViewport(CreateViewport { id: id.clone(), viewport })).then(Step::select(vec![("viewport".to_string(), id)], "replace"))
            }
            ToolEvent::Escape | ToolEvent::Lost => {
                self.hover = None;
                Step::default()
            }
            ToolEvent::Up(_) | ToolEvent::Double(_) | ToolEvent::Finish => Step::default(),
        }
    }

    fn preview(&self, ctx: &ToolContext<'_>) -> Preview {
        let (Some(at), Some((sheet, view))) = (self.hover, Self::target(ctx)) else { return Preview::default() };
        let at = snapped(at, false);
        let viewport = Self::viewport(ctx, &sheet, &view, at);
        if let Some(table) = &viewport.table {
            let window = PaperRect { x: at[0], y: at[1], width: table.width, height: 10.0 * table.text_size };
            return Preview::of(vec![Mark::path(&corners(&window), true, Style::Ghost), Mark::label([at[0], at[1] - 1.0], format!("{}, {}", shown(at[0]), shown(at[1])))]);
        }
        let Some(row) = ctx.snapshot.views.get(&view) else { return Preview::default() };
        let drawing = ctx.inference.view_linework.get(&view);
        let placed = place("preview", &viewport, row, drawing);
        let label = format!("{} · {}, {}", placed.label, shown(at[0]), shown(at[1]));
        drawing_ghost(&placed, drawing, label)
    }

    fn anchor(&self) -> Option<P> {
        self.hover
    }
}
//#endregion 🔖️Place


