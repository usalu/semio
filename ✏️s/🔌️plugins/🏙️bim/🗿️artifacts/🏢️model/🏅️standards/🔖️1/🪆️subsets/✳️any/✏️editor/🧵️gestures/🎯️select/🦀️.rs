//! 🎯️ The select tool and the handles it owns. A press picks the topmost element under the pointer and selects it (shift adds, ctrl or meta subtracts, both invert); a press on an
//! element that is already selected keeps the whole selection until release. Dragging a pressed element moves the selection (`move-elements`), with ctrl, meta or alt held it copies
//! it (`copy-elements`); shift keeps the move orthogonal. A press on nothing starts a marquee (left to right, drawn solid, selects what it contains; right to left, drawn dashed,
//! what it touches), tested against the drawn geometry. With one wall selected its two end handles and its midpoint handle
//! are live: dragging an end moves the wall's end (`set-wall-axis`), dragging the midpoint bends the wall through the pointer (`set-wall-axis` with a bulge). With one slab or roof selected every corner of its outline is a handle: dragging one
//! reshapes the outline (`set-slab-boundary`, `set-roof-footprint`). Pressing an opening and
//! dragging slides it along its host or onto another wall (`move-opening`, with the new host when it lands on another wall). A selected opening shows its distances to both ends of the
//! host; Tab chooses one and a typed number sets it. A section or elevation window picks, extends and boxes the selection as a plan does, on the drawing of its view ([`SectionPick`](semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section::pick::SectionPick)).
//! In the section window the top line of every storey is a handle: dragging it sets the
//! storey height (`set-storey-height`) and every wall, opening and stair that follows the storey follows by inference. While a vertex of a railing, ramp or MEP path or a handle of a stair is
//! dragged, its length and angle (the stair's direction: the angle) can be typed; while the base or top of a column is dragged a typed number sets the column's height. In 3D a press that
//! the host found on the selection drags the selection by how far the pointer travels on the working plane, and the base and top of a selected column are dragged by the height the camera sees.

use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::{Field, GestureKey, Modifiers, Pick, Surface};
use semio_s_artifact_bim_model_coordination::editor::bim::gestures::opening::{create_step, cut_outline, dimension_marks, fitted_offset, host_of, nearest_host_of, offset_at_distance, HostHit};
use semio_s_artifact_bim_model_coordination::editor::bim::gestures::transform::{ghost, move_step};
use semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::mutations::elements::placement;
use crate::editor::bim::gestures::duplicate::minted_targets;
use semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::{axis_ends, axis_length, axis_of, axis_point_at, axis_tangent_at, bulge_through, dist, flatten, from_point2, point2, same, translate, P};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::{length_label, Pointer, Step, Tool, ToolContext, ToolEvent, PICK_PIXELS};
use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::{Mark, Preview, Style};
use semio_s_artifact_bim_model_entities::editor::bim::entities::kind_holding;
use semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::mutations::placement::{placement_issue, width_of};
use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::plan_linework::PlanLinework;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{Axis, TopConstraint, Vertex};
use semio_s_artifact_bim_model_storey_levels::standards::v1::subsets::any::schema::inferences::storey_levels::{target_of as level_target_of, vertical_of};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::plan_linework::PlanVertex;
use std::collections::BTreeMap;

/// 📏️ The flattening tolerance of a dragged arc, in metres.
const FLATTEN_TOLERANCE: f64 = 0.005;
/// 📏️ The height step of the storey height handle and the least height it sets, in metres.
pub const HEIGHT_STEP: f64 = 0.05;
pub const HEIGHT_MINIMUM: f64 = 0.5;
/// 📏️ How far past the section line the storey top handles reach, in metres.
const SECTION_REACH: f64 = 0.5;
/// 🖱️ How many pixels a press must travel before a marquee or a drag counts.
const DRAG_PIXELS: f64 = 4.0;

/// 🔧️ Which handle of a wall is dragged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleKind {
    Start,
    End,
    Curve,
}

#[derive(Clone, Debug, PartialEq)]
enum Mode {
    Idle,
    Marquee { start: P, current: P, merge: &'static str, under: Option<String> },
    Drag { ids: Vec<String>, origin: P, base: P, current: P, copy: bool, dragging: bool, free: bool, release: Option<Pick> },
    Handle { wall: String, kind: HandleKind, current: P },
    Vertex { id: String, index: usize, origin: P, current: P },
    Edge { id: String, index: usize, from: P, current: P, insert: bool },
    ColumnEnd { id: String, upper: bool, value: f64 },
    Route { id: String, index: usize, from: P, current: P, turn: bool },
    Sliding { id: String, from: (String, f64), origin: P, current: P, lift: P, reach: f64, release: Option<Pick> },
    Height { storey: String, value: f64, origin: f64, release: Option<Pick> },
}

/// 🎯️ The select tool: its mode, which distance of the selected opening is typed (`true` the one to the host end) and the element an idle pointer is over in a plan, section or elevation.
pub struct Select {
    mode: Mode,
    focus: Option<bool>,
    hover: Option<String>,
}

impl Default for Select {
    fn default() -> Self {
        Self { mode: Mode::Idle, focus: None, hover: None }
    }
}

//#region 🔖️Handles
/// 🔷️ Which closed outline is reshaped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outline {
    Slab,
    Roof,
    Ceiling,
}

/// 🔧️ The handle positions of the one selected wall, curtain wall or beam: start, end and the midpoint of its axis.
pub fn wall_handles(snapshot: &ModelSnapshot, selected: &[String]) -> Option<(String, [P; 3])> {
    let [only] = selected else { return None };
    let axis = axis_of_element(snapshot, only)?;
    let (start, end) = axis_ends(axis);
    Some((only.clone(), [start, end, axis_point_at(axis, axis_length(axis) / 2.0)]))
}

fn axis_of_element<'a>(snapshot: &'a ModelSnapshot, id: &str) -> Option<&'a Axis> {
    snapshot.walls.get(id).map(|wall| &wall.axis).or_else(|| snapshot.curtain_walls.get(id).map(|wall| &wall.axis)).or_else(|| snapshot.beams.get(id).map(|beam| &beam.axis))
}

fn outline_of<'a>(snapshot: &'a ModelSnapshot, id: &str) -> Option<(Outline, &'a Vec<Vertex>)> {
    snapshot.slabs.get(id).map(|slab| (Outline::Slab, &slab.boundary)).or_else(|| snapshot.roofs.get(id).map(|roof| (Outline::Roof, &roof.footprint))).or_else(|| snapshot.ceilings.get(id).map(|ceiling| (Outline::Ceiling, &ceiling.boundary)))
}

/// 🔧️ The corners of the outline of the one selected slab, roof or ceiling: the handles the author drags to reshape it.
pub fn outline_handles(snapshot: &ModelSnapshot, selected: &[String]) -> Option<(String, Outline, Vec<P>)> {
    let [only] = selected else { return None };
    outline_of(snapshot, only).map(|(outline, vertices)| (only.clone(), outline, vertices.iter().map(|vertex| from_point2(vertex.point)).collect()))
}

/// ➗️ The midpoints of the edges of a closed ring, in edge order.
fn edge_midpoints(corners: &[P]) -> Vec<P> {
    (0..corners.len()).map(|index| {
        let (a, b) = (corners[index], corners[(index + 1) % corners.len()]);
        [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
    }).collect()
}

/// 📏️ The length of the handle that turns a stair, in metres.
const STAIR_ARM: f64 = 1.0;

/// 🔧️ The plan points of the open path of the one selected element: the vertices of an MEP element, a railing or a ramp, or the foot of a stair and the end of its direction arm.
pub fn route_handles(snapshot: &ModelSnapshot, selected: &[String]) -> Option<(String, Vec<P>)> {
    let [only] = selected else { return None };
    let points = snapshot
        .mep_elements
        .get(only)
        .map(|element| element.path.iter().map(|vertex| [vertex.x, vertex.y]).collect())
        .or_else(|| snapshot.railings.get(only).map(|railing| railing.path.iter().map(|point| from_point2(*point)).collect()))
        .or_else(|| snapshot.ramps.get(only).map(|ramp| ramp.path.iter().map(|vertex| from_point2(vertex.point)).collect()))
        .or_else(|| snapshot.stairs.get(only).map(|stair| {
            let foot = from_point2(stair.start);
            vec![foot, [foot[0] + STAIR_ARM * stair.direction.cos(), foot[1] + STAIR_ARM * stair.direction.sin()]]
        }))?;
    Some((only.clone(), points))
}

fn apart(points: &[P]) -> bool {
    points.windows(2).all(|pair| dist(pair[0], pair[1]) > 1e-6)
}

/// 🔷️ The mutation that moves handle `index` of the open path of `id` to the plan point `to`; none when it does not exist, does not move or would leave two neighbours on one point.
fn dragged_route(snapshot: &ModelSnapshot, id: &str, index: usize, to: P) -> Option<ModelMutation> {
    if let Some(element) = snapshot.mep_elements.get(id) {
        let vertex = element.path.get(index)?;
        let mut path = element.path.clone();
        path[index] = semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Point3 { x: to[0], y: to[1], z: vertex.z };
        let apart = |a: &semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Point3, b: &semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Point3| (b.x - a.x).hypot(b.y - a.y).hypot(b.z - a.z) > 1e-6;
        return (path != element.path && path.windows(2).all(|pair| apart(&pair[0], &pair[1]))).then(|| ModelMutation::SetMepElement(semio_s_artifact_bim_model_mut_any_158::standards::v1::subsets::any::schema::mutations::set_mep_element::SetMepElement { id: id.into(), storey: None, system: None, shape: None, path: Some(path), name: None }));
    }
    if let Some(railing) = snapshot.railings.get(id) {
        let mut path = railing.path.clone();
        *path.get_mut(index)? = point2(to);
        let fits = path != railing.path && apart(&path.iter().map(|point| from_point2(*point)).collect::<Vec<_>>());
        return fits.then(|| ModelMutation::SetRailing(semio_s_artifact_bim_model_mut_any_63::standards::v1::subsets::any::schema::mutations::set_railing::SetRailing { id: id.into(), path: Some(path), height: None, post_spacing: None, profile: None, post_profile: None, baluster: None, infill: None, host: None, material: None, base_offset: None, name: None }));
    }
    if let Some(ramp) = snapshot.ramps.get(id) {
        let mut path = ramp.path.clone();
        path.get_mut(index)?.point = point2(to);
        let fits = path != ramp.path && apart(&path.iter().map(|vertex| from_point2(vertex.point)).collect::<Vec<_>>());
        return fits.then(|| ModelMutation::SetRamp(semio_s_artifact_bim_model_mut_any_91::standards::v1::subsets::any::schema::mutations::set_ramp::SetRamp { id: id.into(), path: Some(path), width: None, landing_start: None, landing_end: None, landing_turn: None, max_slope: None, thickness: None, material: None, base_offset: None, top: None, railing_left: None, railing_right: None, name: None }));
    }
    let stair = snapshot.stairs.get(id)?;
    let foot = from_point2(stair.start);
    let (start, direction) = match index {
        0 => ((!same(foot, to)).then(|| point2(to))?.into(), None),
        1 if !same(foot, to) => (None, Some((to[1] - foot[1]).atan2(to[0] - foot[0])).filter(|direction| (direction - stair.direction).abs() > 1e-9)),
        _ => return None,
    };
    (start.is_some() || direction.is_some()).then(|| ModelMutation::SetStair(semio_s_artifact_bim_model_mut_any_81::standards::v1::subsets::any::schema::mutations::set_stair::SetStair { id: id.into(), start, direction, width: None, flight: None, top: None, max_riser: None, min_tread: None, stringer: None, nosing: None, tread_thickness: None, riser: None, landing_depth: None, name: None }))
}

/// 🔷️ The outline with its corner `index` moved to `to`, every bulge kept; none for an index past the end.
fn moved_corner(vertices: &[Vertex], index: usize, to: P) -> Option<Vec<Vertex>> {
    (index < vertices.len()).then(|| vertices.iter().enumerate().map(|(position, vertex)| if position == index { Vertex { point: point2(to), bulge: vertex.bulge } } else { vertex.clone() }).collect())
}

/// ➕️ The outline with a new corner at `to` on edge `index`; both halves of the edge are straight.
fn inserted_corner(vertices: &[Vertex], index: usize, to: P) -> Option<Vec<Vertex>> {
    let mut changed = vertices.to_vec();
    changed.get_mut(index)?.bulge = 0.0;
    changed.insert(index + 1, Vertex { point: point2(to), bulge: 0.0 });
    Some(changed)
}

/// ➖️ The outline without corner `index`; none below four corners.
fn removed_corner(vertices: &[Vertex], index: usize) -> Option<Vec<Vertex>> {
    (vertices.len() > 3 && index < vertices.len()).then(|| {
        let mut changed = vertices.to_vec();
        changed.remove(index);
        let before = (index + changed.len() - 1) % changed.len();
        changed[before].bulge = 0.0;
        changed
    })
}

/// ↔️ The outline with edge `index` shifted by `by`.
fn shifted_edge(vertices: &[Vertex], index: usize, by: P) -> Option<Vec<Vertex>> {
    let count = vertices.len();
    (index < count).then(|| vertices.iter().enumerate().map(|(position, vertex)| if position == index || position == (index + 1) % count { Vertex { point: point2(translate(from_point2(vertex.point), by)), bulge: vertex.bulge } } else { vertex.clone() }).collect())
}

/// 🔷️ The mutation that writes `boundary` as the outline of the slab, roof or ceiling `id`; none when it does not change it.
fn set_outline(snapshot: &ModelSnapshot, id: &str, boundary: Vec<Vertex>) -> Option<ModelMutation> {
    let (outline, current) = outline_of(snapshot, id)?;
    if *current == boundary {
        return None;
    }
    Some(match outline {
        Outline::Slab => ModelMutation::SetSlabBoundary(semio_s_artifact_bim_model_mut_any_5::standards::v1::subsets::any::schema::mutations::set_slab_boundary::SetSlabBoundary { id: id.into(), boundary, holes: snapshot.slabs.get(id)?.holes.clone() }),
        Outline::Roof => ModelMutation::SetRoofFootprint(semio_s_artifact_bim_model_mut_any_7::standards::v1::subsets::any::schema::mutations::set_roof_footprint::SetRoofFootprint { id: id.into(), footprint: boundary }),
        Outline::Ceiling => ModelMutation::SetCeilingBoundary(semio_s_artifact_bim_model_mut_any_26::standards::v1::subsets::any::schema::mutations::set_ceiling_boundary::SetCeilingBoundary { id: id.into(), boundary, holes: snapshot.ceilings.get(id)?.holes.clone() }),
    })
}

/// 🔧️ The mutation that writes `axis` as the axis of the wall, curtain wall or beam `id`; none when it does not change it.
fn set_axis(snapshot: &ModelSnapshot, id: &str, axis: Axis) -> Option<ModelMutation> {
    if axis_of_element(snapshot, id)? == &axis {
        return None;
    }
    Some(if snapshot.walls.get(id).is_some() {
        ModelMutation::SetWallAxis(semio_s_artifact_bim_model_mut_any_161::standards::v1::subsets::any::schema::mutations::set_wall_axis::SetWallAxis { id: id.into(), axis })
    } else if snapshot.curtain_walls.get(id).is_some() {
        ModelMutation::SetCurtainWall(semio_s_artifact_bim_model_mut_any_171::standards::v1::subsets::any::schema::mutations::set_curtain_wall::SetCurtainWall { id: id.into(), axis: Some(axis), base_offset: None, top: None, name: None })
    } else {
        ModelMutation::SetBeamAxis(semio_s_artifact_bim_model_mut_any_163::standards::v1::subsets::any::schema::mutations::set_beam_axis::SetBeamAxis { id: id.into(), axis })
    })
}

/// 🏛️ The base and top elevation of a column.
fn column_span(snapshot: &ModelSnapshot, inference: &ModelInference, id: &str) -> Option<(f64, f64)> {
    let column = snapshot.columns.get(id)?;
    let own = inference.storey_levels.get(&column.storey)?;
    Some(vertical_of(column.base_offset, &column.top, own, level_target_of(&column.top, &inference.storey_levels)))
}

/// 🏛️ Where the one selected column stands in a section, with its base and top elevation.
fn column_ends(snapshot: &ModelSnapshot, inference: &ModelInference, selected: &[String], start: P, end: P) -> Option<(String, f64, f64, f64)> {
    let [only] = selected else { return None };
    let position = from_point2(snapshot.columns.get(only)?.position);
    let (base, top) = column_span(snapshot, inference, only)?;
    let length = dist(start, end);
    let along = if length > 0.0 { ((position[0] - start[0]) * (end[0] - start[0]) + (position[1] - start[1]) * (end[1] - start[1])) / length } else { 0.0 };
    Some((only.clone(), along, base, top))
}

/// 🏛️ The handle dots on the base and top of the one selected column in a section.
pub fn column_marks(snapshot: &ModelSnapshot, inference: &ModelInference, selected: &[String], start: P, end: P) -> Vec<Mark> {
    column_ends(snapshot, inference, selected, start, end).map(|(_, along, base, top)| vec![Mark::dot([along, base], Style::Handle), Mark::dot([along, top], Style::Handle)]).unwrap_or_default()
}

/// ↕️ The elevation a pointer means while the base or top of column `id` is dragged: the height in a section, in 3D the height at which the camera sees the column under the pointer.
fn level_of(ctx: &ToolContext<'_>, id: &str, at: P) -> Option<f64> {
    match &ctx.surface {
        Surface::Section { .. } => Some(at[1]),
        Surface::World { .. } => ctx.eye?.height(at, from_point2(ctx.snapshot.columns.get(id)?.position)),
        _ => None,
    }
}

/// 🏛️ The drag a press in 3D starts when its ray passes within `reach` of the top or base of the one selected column.
fn column_in_world(ctx: &ToolContext<'_>, at: P, reach: f64) -> Option<Mode> {
    let ([only], Some(eye), Surface::World { .. }) = (ctx.selected, ctx.eye, &ctx.surface) else { return None };
    let position = from_point2(ctx.snapshot.columns.get(only)?.position);
    let (base, top) = column_span(ctx.snapshot, ctx.inference, only)?;
    [(true, top), (false, base)].into_iter().find(|(_, level)| eye.distance(at, [position[0], position[1], *level]) <= reach).map(|(upper, value)| Mode::ColumnEnd { id: only.clone(), upper, value })
}

/// 🚚️ Where the reference point of a dragged selection goes: the snapped pointer, or for a reference that lies on no element the pointer itself, with shift held along one axis only.
fn travel(ctx: &mut ToolContext<'_>, pointer: &Pointer, base: P, ids: &[String], free: bool) -> P {
    if !free {
        return ctx.snapped(pointer, Some(base), ids, &[]).point;
    }
    let at = pointer.at;
    match pointer.modifiers.shift {
        false => at,
        true if (at[0] - base[0]).abs() >= (at[1] - base[1]).abs() => [at[0], base[1]],
        true => [base[0], at[1]],
    }
}

/// ↕️ The mutation that moves the top or base of a column to the elevation `to`, snapped to the height step; none when it does not move or would leave the column too short.
fn dragged_column(snapshot: &ModelSnapshot, inference: &ModelInference, id: &str, upper: bool, to: f64) -> Option<ModelMutation> {
    let (base, top) = column_span(snapshot, inference, id)?;
    let by = ((to - if upper { top } else { base }) / HEIGHT_STEP).round() * HEIGHT_STEP;
    let height = if upper { top + by - base } else { top - base - by };
    if height < HEIGHT_STEP {
        return None;
    }
    raised_column(snapshot, id, upper, by)
}

/// ↕️ The mutation that raises the top or the base of column `id` by `by` metres; none when it does not move.
fn raised_column(snapshot: &ModelSnapshot, id: &str, upper: bool, by: f64) -> Option<ModelMutation> {
    let column = snapshot.columns.get(id)?;
    if by.abs() < 1e-9 {
        return None;
    }
    let raised = |offset: f64| offset + by;
    let (base_offset, constraint) = if upper {
        let constraint = match column.top.clone() {
            TopConstraint::Unconnected { height } => TopConstraint::Unconnected { height: raised(height) },
            TopConstraint::StoreyTop { offset } => TopConstraint::StoreyTop { offset: raised(offset) },
            TopConstraint::Storey { storey, offset } => TopConstraint::Storey { storey, offset: raised(offset) },
            TopConstraint::Roof { roof, offset } => TopConstraint::Roof { roof, offset: raised(offset) },
            TopConstraint::Slab { slab, offset } => TopConstraint::Slab { slab, offset: raised(offset) },
            TopConstraint::Ceiling { ceiling, offset } => TopConstraint::Ceiling { ceiling, offset: raised(offset) },
        };
        (None, Some(constraint))
    } else {
        let constraint = match column.top {
            TopConstraint::Unconnected { height } => Some(TopConstraint::Unconnected { height: height - by }),
            _ => None,
        };
        (Some(raised(column.base_offset)), constraint)
    };
    Some(ModelMutation::SetColumn(semio_s_artifact_bim_model_mut_any_66::standards::v1::subsets::any::schema::mutations::set_column::SetColumn { id: id.into(), column_type: None, position: None, rotation: None, base_offset, top: constraint, name: None }))
}

/// 🕳️ The one selected opening with its host and width.
pub(crate) fn selected_opening<'a>(snapshot: &'a ModelSnapshot, selected: &'a [String]) -> Option<(&'a String, &'a semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::Opening, HostHit, f64)> {
    let [only] = selected else { return None };
    let opening = snapshot.openings.get(only)?;
    Some((only, opening, host_of(snapshot, &opening.host, opening.offset)?, width_of(snapshot, opening)?))
}

/// 🔧️ The marks of the live handles in a plan: the distances of the one selected opening to both host ends, a handle dot on both ends and the midpoint of the one selected wall, curtain wall or beam, on every corner and edge of the
/// one selected slab, roof or ceiling and on every point of the one selected MEP element, railing, ramp or stair.
pub fn plan_marks(snapshot: &ModelSnapshot, selected: &[String]) -> Vec<Mark> {
    let wall = wall_handles(snapshot, selected).map(|(_, handles)| handles.to_vec()).unwrap_or_default();
    let corners = outline_handles(snapshot, selected).map(|(_, _, corners)| corners).unwrap_or_default();
    let edges = edge_midpoints(&corners);
    let route = route_handles(snapshot, selected).map(|(_, vertices)| vertices).unwrap_or_default();
    let dimensions = selected_opening(snapshot, selected).map(|(_, opening, host, width)| dimension_marks(&host, opening.offset, width, None)).unwrap_or_default();
    wall.into_iter().chain(corners).chain(route).map(|at| Mark::dot(at, Style::Handle)).chain(edges.into_iter().map(|at| Mark::dot(at, Style::Selection))).chain(dimensions).collect()
}

/// 🔧️ The marks of the storey top handles in a section: a guide along the top of every storey with a handle dot at its left end.
pub fn section_marks(inference: &ModelInference, start: P, end: P) -> Vec<Mark> {
    let length = dist(start, end);
    inference.storey_levels.values().flat_map(|level| [Mark::path(&[[-SECTION_REACH, level.top_elevation], [length + SECTION_REACH, level.top_elevation]], false, Style::Guide), Mark::dot([-SECTION_REACH, level.top_elevation], Style::Handle)]).collect()
}

fn handle_at(handles: &[P; 3], at: P, reach: f64) -> Option<HandleKind> {
    [(HandleKind::Start, handles[0]), (HandleKind::End, handles[1]), (HandleKind::Curve, handles[2])].into_iter().filter(|(_, handle)| dist(*handle, at) <= reach).min_by(|a, b| dist(a.1, at).total_cmp(&dist(b.1, at))).map(|(kind, _)| kind)
}

fn corner_at(corners: &[P], at: P, reach: f64) -> Option<usize> {
    corners.iter().enumerate().filter(|(_, corner)| dist(**corner, at) <= reach).min_by(|a, b| dist(*a.1, at).total_cmp(&dist(*b.1, at))).map(|(index, _)| index)
}

fn dragged_axis(snapshot: &ModelSnapshot, id: &str, kind: HandleKind, to: P) -> Option<Axis> {
    let axis = axis_of_element(snapshot, id)?;
    let (start, end) = axis_ends(axis);
    match kind {
        HandleKind::Start => (!same(to, end)).then(|| axis_of(to, end, semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::axis_bulge(axis))),
        HandleKind::End => (!same(to, start)).then(|| axis_of(start, to, semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::axis_bulge(axis))),
        HandleKind::Curve => Some(axis_of(start, end, bulge_through(start, to, end).unwrap_or(0.0))),
    }
}

/// 🔧️ The fixed end a dragged axis end is measured from.
fn fixed_end(snapshot: &ModelSnapshot, id: &str, kind: HandleKind) -> Option<P> {
    axis_of_element(snapshot, id).map(|axis| axis_ends(axis)).map(|(start, end)| if kind == HandleKind::Start { end } else { start })
}
//#endregion 🔖️Handles

//#region 🔖️Picking
fn linework<'a>(ctx: &'a ToolContext<'_>) -> Option<&'a PlanLinework> {
    ctx.storey().and_then(|storey| ctx.inference.plan_linework.get(storey))
}

fn target_of(ctx: &ToolContext<'_>, id: &str) -> Option<(String, String)> {
    kind_holding(ctx.snapshot, id).map(|row| (row.kind.to_string(), id.to_string()))
}

/// 👪️ The group that holds the element.
fn group_of<'a>(snapshot: &'a semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot, id: &str) -> Option<&'a str> {
    snapshot.groups.iter().find(|(_, group)| group.members.iter().any(|member| member == id)).map(|(group, _)| group.as_str())
}

/// 👪️ What a pick of `id` selects: the shown members of its group, the element alone inside the entered group or without one.
fn expanded(ctx: &ToolContext<'_>, id: &str) -> Vec<(String, String)> {
    let sees = ctx.sees();
    match group_of(ctx.snapshot, id).filter(|group| *group != ctx.entered).and_then(|group| ctx.snapshot.groups.get(group)) {
        Some(group) => group.members.iter().filter(|member| sees(member)).filter_map(|member| target_of(ctx, member)).collect(),
        None => target_of(ctx, id).into_iter().collect(),
    }
}

/// 🖱️ What a context menu opened at `pointer` selects first: the element there with its group, nothing when it is selected already or nothing lies there.
pub fn context_pick(ctx: &ToolContext<'_>, pointer: &Pointer) -> Step {
    let reach = pointer.tolerance * PICK_PIXELS;
    if on_handle(ctx, pointer.at, reach * 1.5) {
        return Step::default();
    }
    match ctx.pick_shown(pointer.at, reach) {
        Some(id) if !ctx.selected.contains(&id) => {
            let targets = expanded(ctx, &id);
            if targets.is_empty() {
                Step::default()
            } else {
                Step { enter: leaving(ctx, Some(&id)), ..Step::select(targets, "replace") }
            }
        }
        _ => Step::default(),
    }
}

/// 🔧️ Whether `at` lies on a handle of the selection, which a context menu keeps.
fn on_handle(ctx: &ToolContext<'_>, at: P, reach: f64) -> bool {
    if let Surface::Section { start, end } = &ctx.surface {
        return column_ends(ctx.snapshot, ctx.inference, ctx.selected, *start, *end).is_some_and(|(_, along, base, top)| corner_at(&[[along, base], [along, top]], at, reach).is_some());
    }
    wall_handles(ctx.snapshot, ctx.selected).is_some_and(|(_, handles)| handle_at(&handles, at, reach).is_some())
        || outline_handles(ctx.snapshot, ctx.selected).is_some_and(|(_, _, corners)| corner_at(&corners, at, reach).or_else(|| corner_at(&edge_midpoints(&corners), at, reach)).is_some())
        || route_handles(ctx.snapshot, ctx.selected).is_some_and(|(_, vertices)| corner_at(&vertices, at, reach).is_some())
}

/// 🚪️ Leaving the entered group when the picked element is not one of its members.
fn leaving(ctx: &ToolContext<'_>, id: Option<&str>) -> Option<String> {
    (!ctx.entered.is_empty() && id.and_then(|id| group_of(ctx.snapshot, id)) != Some(ctx.entered)).then(String::new)
}

/// 🧩️ The drawn paths of every element of a plan, arcs flattened, each with whether it is closed.
fn element_paths(linework: &PlanLinework) -> BTreeMap<&str, Vec<(Vec<P>, bool)>> {
    let path = |vertices: &[PlanVertex], closed: bool| -> Vec<P> {
        let edges = if closed { vertices.len() } else { vertices.len().saturating_sub(1) };
        let mut points: Vec<P> = vertices.first().map(|v| vec![[v.x, v.y]]).unwrap_or_default();
        for index in 0..edges {
            let (a, b) = (&vertices[index], &vertices[(index + 1) % vertices.len()]);
            points.extend(flatten([a.x, a.y], [b.x, b.y], a.bulge, FLATTEN_TOLERANCE).into_iter().skip(1));
        }
        points
    };
    let mut found: BTreeMap<&str, Vec<(Vec<P>, bool)>> = BTreeMap::new();
    for region in linework.regions.iter().filter(|region| !region.element.is_empty()) {
        found.entry(region.element.as_str()).or_default().push((path(&region.outer, true), true));
    }
    for line in linework.polylines.iter().filter(|line| !line.element.is_empty()) {
        found.entry(line.element.as_str()).or_default().push((path(&line.vertices, line.closed), line.closed));
    }
    found
}

/// 🫳️ The dashed outlines of the element `id` the idle pointer is over, from paths gathered once per model and lists.
fn hover_marks(ctx: &ToolContext<'_>, id: &str) -> Vec<Mark> {
    let outlined = |paths: &[(Vec<P>, bool)]| -> Vec<Mark> { paths.iter().map(|(points, closed)| Mark::path(points, *closed, Style::Selection)).collect() };
    if matches!(ctx.surface, Surface::Section { .. }) {
        return ctx.section_pick().map(|pick| outlined(&pick.paths_of(id))).unwrap_or_default();
    }
    let Some((storey, linework)) = ctx.storey().zip(linework(ctx)) else { return Vec::new() };
    let paths = ctx.memo("hover-paths", &ctx.view_key(storey), || element_paths(linework).into_iter().map(|(element, paths)| (element.to_string(), paths)).collect::<BTreeMap<_, _>>());
    paths.get(id).map(|paths| outlined(paths)).unwrap_or_default()
}

fn in_marquee(start: P, end: P) -> [f64; 4] {
    [start[0].min(end[0]), start[1].min(end[1]), start[0].max(end[0]), start[1].max(end[1])]
}

fn inside_rect(rect: [f64; 4], at: P) -> bool {
    at[0] >= rect[0] && at[0] <= rect[2] && at[1] >= rect[1] && at[1] <= rect[3]
}

/// ✂️ Whether the segment `a`..`b` meets the rectangle (Liang-Barsky).
fn meets_rect(rect: [f64; 4], a: P, b: P) -> bool {
    let (mut enter, mut leave) = (0.0_f64, 1.0_f64);
    for (from, delta, low, high) in [(a[0], b[0] - a[0], rect[0], rect[2]), (a[1], b[1] - a[1], rect[1], rect[3])] {
        if delta.abs() < 1e-12 {
            if from < low || from > high {
                return false;
            }
        } else {
            let (first, second) = ((low - from) / delta, (high - from) / delta);
            enter = enter.max(first.min(second));
            leave = leave.min(first.max(second));
        }
    }
    enter <= leave
}

fn surrounds(ring: &[P], at: P) -> bool {
    let edges = ring.iter().zip(ring.iter().cycle().skip(1));
    edges.filter(|(a, b)| (a[1] > at[1]) != (b[1] > at[1]) && at[0] < a[0] + (at[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0])).count() % 2 == 1
}

fn crosses(rect: [f64; 4], (points, closed): &(Vec<P>, bool)) -> bool {
    points.windows(2).any(|pair| meets_rect(rect, pair[0], pair[1])) || points.iter().any(|at| inside_rect(rect, *at)) || (*closed && surrounds(points, [rect[0], rect[1]]))
}

/// ⬛️ What a click on an area picks at `at`: the smallest element whose area holds the point, or the one beneath it where that one is the selection already, so a repeated click goes down through the stack and round again. With a modifier it never goes down: adding takes the topmost, removing or inverting the selected one of the stack.
fn under(ctx: &ToolContext<'_>, at: P, merge: &str) -> Option<String> {
    let mut stack: Vec<(String, Vec<(String, String)>)> = Vec::new();
    for id in ctx.pick_areas(at).into_iter().filter(|id| target_of(ctx, id).is_some()) {
        let targets = expanded(ctx, &id);
        if !stack.iter().any(|(_, listed)| *listed == targets) {
            stack.push((id, targets));
        }
    }
    let selected = |targets: &[(String, String)]| targets.iter().all(|(_, id)| ctx.selected.contains(id));
    let next = match merge {
        "replace" => stack.iter().position(|(_, targets)| targets.len() == ctx.selected.len() && selected(targets)).map_or(0, |index| (index + 1) % stack.len()),
        "additive" => 0,
        _ => stack.iter().position(|(_, targets)| selected(targets)).unwrap_or(0),
    };
    stack.into_iter().nth(next).map(|(id, _)| id)
}

fn marquee_targets(ctx: &ToolContext<'_>, start: P, end: P) -> Vec<(String, String)> {
    let section = ctx.section_pick();
    let paths = match &ctx.surface {
        Surface::Section { .. } => section.as_ref().map(|pick| pick.element_paths()),
        _ => linework(ctx).map(element_paths),
    };
    let Some(paths) = paths else { return Vec::new() };
    let rect = in_marquee(start, end);
    let crossing = end[0] < start[0];
    let shown = ctx.shown();
    let sees = ctx.sees();
    let reaches = |element: &str| if matches!(ctx.surface, Surface::Section { .. }) { shown.element(element) } else { sees(element) };
    let hits: Vec<String> = paths
        .into_iter()
        .filter(|(element, _)| reaches(element))
        .filter(|(_, paths)| if crossing { paths.iter().any(|path| crosses(rect, path)) } else { paths.iter().all(|(points, _)| points.iter().all(|at| inside_rect(rect, *at))) })
        .map(|(element, _)| element.to_string())
        .collect();
    semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::grouped(ctx.snapshot, &hits, ctx.entered)
        .iter()
        .filter(|member| reaches(member))
        .filter_map(|member| target_of(ctx, member))
        .map(|(kind, id)| (id, kind))
        .collect::<BTreeMap<_, _>>()
        .into_iter()
        .map(|(id, kind)| (kind, id))
        .collect()
}
//#endregion 🔖️Picking

impl Select {
    fn down(&mut self, ctx: &mut ToolContext<'_>, pointer: &Pointer) -> Step {
        let reach = pointer.tolerance * PICK_PIXELS;
        if let Surface::Section { start, end } = &ctx.surface {
            let length = dist(*start, *end);
            let [u, v] = pointer.at;
            if let Some((id, along, base, top)) = column_ends(ctx.snapshot, ctx.inference, ctx.selected, *start, *end) {
                if let Some(index) = corner_at(&[[along, base], [along, top]], pointer.at, reach * 1.5) {
                    self.mode = Mode::ColumnEnd { id, upper: index == 1, value: v };
                    return Step::default();
                }
            }
            let hit = ctx.inference.storey_levels.iter().find(|(_, level)| (v - level.top_elevation).abs() <= reach && u >= -SECTION_REACH - reach && u <= length + SECTION_REACH + reach).map(|(storey, level)| (storey.clone(), level.top_elevation));
            let picked = ctx.pick_shown(pointer.at, reach).filter(|id| target_of(ctx, id).is_some());
            let merge = pointer.modifiers.merge();
            if let Some((storey, value)) = hit {
                let release = picked.map(|id| Pick { targets: expanded(ctx, &id), merge });
                self.mode = Mode::Height { storey, value, origin: v, release };
                return Step::default();
            }
            return match picked {
                Some(id) => Step { enter: leaving(ctx, Some(&id)), ..Step::select(expanded(ctx, &id), merge) },
                None => self.marquee(ctx, pointer),
            };
        }
        if let Some(mode) = column_in_world(ctx, pointer.at, reach * 1.5) {
            self.mode = mode;
            return Step::default();
        }
        if let Some((wall, handles)) = wall_handles(ctx.snapshot, ctx.selected) {
            if let Some(kind) = handle_at(&handles, pointer.at, reach * 1.5) {
                let current = match kind {
                    HandleKind::Start => handles[0],
                    HandleKind::End => handles[1],
                    HandleKind::Curve => handles[2],
                };
                self.mode = Mode::Handle { wall, kind, current };
                return Step::default();
            }
        }
        if let Some((id, _, corners)) = outline_handles(ctx.snapshot, ctx.selected) {
            if let Some(index) = corner_at(&corners, pointer.at, reach * 1.5) {
                self.mode = Mode::Vertex { id, index, origin: corners[index], current: corners[index] };
                return Step::default();
            }
            let midpoints = edge_midpoints(&corners);
            if let Some(index) = corner_at(&midpoints, pointer.at, reach * 1.5) {
                self.mode = Mode::Edge { id, index, from: midpoints[index], current: midpoints[index], insert: pointer.modifiers.copies() };
                return Step::default();
            }
        }
        if let Some((id, vertices)) = route_handles(ctx.snapshot, ctx.selected) {
            if let Some(index) = corner_at(&vertices, pointer.at, reach * 1.5) {
                let turn = index == 1 && ctx.snapshot.stairs.get(&id).is_some();
                self.mode = Mode::Route { from: vertices[if turn { 0 } else { index }], current: vertices[index], turn, id, index };
                return Step::default();
            }
        }
        let hit = ctx.pick_element(pointer.at, reach);
        if matches!(ctx.surface, Surface::World { .. }) {
            return match hit.filter(|id| ctx.selected.contains(id)).and_then(|id| target_of(ctx, &id)) {
                Some(target) => self.press(ctx, pointer, target, reach),
                None => self.seize(ctx, pointer, reach),
            };
        }
        match hit.and_then(|id| target_of(ctx, &id)) {
            Some((kind, id)) => self.press(ctx, pointer, (kind, id), reach),
            None => self.marquee(ctx, pointer),
        }
    }

    /// 🔲️ A press on nothing: a selection box starts, and without a held modifier the selection is dropped.
    fn marquee(&mut self, ctx: &ToolContext<'_>, pointer: &Pointer) -> Step {
        let merge = pointer.modifiers.merge();
        self.mode = Mode::Marquee { start: pointer.at, current: pointer.at, merge, under: under(ctx, pointer.at, merge) };
        let step = if merge == "replace" { Step::select(Vec::new(), "replace") } else { Step::default() };
        Step { enter: leaving(ctx, None), ..step }
    }

    /// 👆️ A press on an element: a selected one keeps the selection until release, another one is picked at once; what is pressed can then be dragged.
    fn press(&mut self, ctx: &mut ToolContext<'_>, pointer: &Pointer, target: (String, String), reach: f64) -> Step {
        let (merge, id) = (pointer.modifiers.merge(), target.1.clone());
        let held = ctx.selected.contains(&id);
        let targets = expanded(ctx, &id);
        let enter = leaving(ctx, Some(&id));
        if !held && merge == "subtractive" {
            return Step { enter, ..Step::select(targets, merge) };
        }
        let mut ids = if held || merge != "replace" { ctx.selected.to_vec() } else { Vec::new() };
        if !held {
            ids.extend(targets.iter().map(|(_, member)| member.clone()).filter(|member| !ctx.selected.contains(member) || merge == "replace"));
        }
        let release = (held && !matches!(ctx.surface, Surface::World { .. })).then(|| Pick { targets: targets.clone(), merge });
        ids.retain(|id| placement(ctx.snapshot, id).is_some());
        match ctx.snapshot.openings.get(&id) {
            Some(opening) if ids.is_empty() => self.mode = Mode::Sliding { id, from: (opening.host.clone(), opening.offset), origin: pointer.at, current: pointer.at, lift: [0.0, 0.0], reach, release },
            _ => {
                let base = ctx.snapped(pointer, None, &[], &[]).point;
                self.mode = Mode::Drag { ids, origin: pointer.at, base, current: base, copy: false, dragging: false, free: false, release };
            }
        }
        let step = if held { Step::default() } else { Step::select(targets, merge) };
        Step { enter, ..step }
    }

    /// 🫳️ A press in 3D that the host found on the selection although the point of the working plane below the pointer is off it (a tall element seen at an angle): what is selected is dragged by
    /// how far that point travels, without snapping it to anything.
    fn seize(&mut self, ctx: &mut ToolContext<'_>, pointer: &Pointer, reach: f64) -> Step {
        let ids: Vec<String> = ctx.selected.iter().filter(|id| placement(ctx.snapshot, id).is_some()).cloned().collect();
        if !ids.is_empty() {
            self.mode = Mode::Drag { ids, origin: pointer.at, base: pointer.at, current: pointer.at, copy: false, dragging: false, free: true, release: None };
        } else if let Some((id, opening, host, _)) = selected_opening(ctx.snapshot, ctx.selected) {
            let stands = axis_point_at(&host.axis, opening.offset);
            let lift = [stands[0] - pointer.at[0], stands[1] - pointer.at[1]];
            self.mode = Mode::Sliding { id: id.clone(), from: (opening.host.clone(), opening.offset), origin: pointer.at, current: stands, lift, reach, release: None };
        }
        Step::default()
    }

    /// 🚚️ Releases a drag of the selection: a move, or with `copy` a copy that becomes the selection.
    fn drop_elements(ctx: &mut ToolContext<'_>, ids: Vec<String>, vector: P, copy: bool) -> Step {
        if ids.is_empty() || vector[0].hypot(vector[1]) < 1e-9 {
            return Step::default();
        }
        if !copy {
            return move_step(ctx, &ids, vector);
        }
        let prefix = ctx.mint("copy");
        let targets = minted_targets(ctx, &ids, &prefix, 1);
        let mutation = ModelMutation::CopyElements(semio_s_artifact_bim_model_mut_any_179::standards::v1::subsets::any::schema::mutations::copy_elements::CopyElements { ids, vector: point2(vector), prefix });
        Step { pick: Some(Pick { targets, merge: "replace" }), ..Step::write(ctx, mutation) }
    }

    fn slide(&self, ctx: &ToolContext<'_>, id: &str, from: &(String, f64), at: P, reach: f64) -> Option<(HostHit, f64, ModelMutation, bool)> {
        let opening = ctx.snapshot.openings.get(id)?;
        let host = nearest_host_of(ctx, at, reach)?;
        let width = width_of(ctx.snapshot, opening)?;
        let offset = fitted_offset(host.length, width, host.offset)?;
        let mutation = ModelMutation::MoveOpening(semio_s_artifact_bim_model_mut_any_79::standards::v1::subsets::any::schema::mutations::move_opening::MoveOpening { id: id.to_string(), offset, host: (host.host != opening.host).then(|| host.host.clone()) });
        let moved = host.host != from.0 || (offset - from.1).abs() > 1e-9;
        let fits = placement_issue(ctx.snapshot, Some(id), &host.host, host.length, offset, width).is_none();
        Some((host, offset, mutation, moved && fits))
    }

    fn release(&mut self, ctx: &mut ToolContext<'_>, pointer: &Pointer) -> Step {
        let reach = pointer.tolerance * PICK_PIXELS;
        let mode = std::mem::replace(&mut self.mode, Mode::Idle);
        match mode {
            Mode::Idle => Step::default(),
            Mode::Marquee { start, merge, under, .. } => {
                if dist(start, pointer.at) <= DRAG_PIXELS * pointer.tolerance {
                    return under.map_or_else(Step::default, |id| Step { enter: leaving(ctx, Some(&id)), ..Step::select(expanded(ctx, &id), merge) });
                }
                Step::select(marquee_targets(ctx, start, pointer.at), merge)
            }
            Mode::Handle { wall, kind, .. } => {
                let to = if kind == HandleKind::Curve { pointer.at } else { ctx.snapped(pointer, fixed_end(ctx.snapshot, &wall, kind), std::slice::from_ref(&wall), &[]).point };
                dragged_axis(ctx.snapshot, &wall, kind, to).and_then(|axis| set_axis(ctx.snapshot, &wall, axis)).map_or_else(Step::default, |mutation| Step::write(ctx, mutation))
            }
            Mode::Vertex { id, index, origin, .. } => {
                let still = dist(origin, pointer.at) <= DRAG_PIXELS * pointer.tolerance;
                if still && pointer.modifiers.copies() && outline_of(ctx.snapshot, &id).is_some_and(|(_, vertices)| vertices.len() <= 3) {
                    return Step::refuse(semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::CORNER_MINIMUM);
                }
                let boundary = match outline_of(ctx.snapshot, &id) {
                    Some((_, vertices)) if still => pointer.modifiers.copies().then(|| removed_corner(vertices, index)).flatten(),
                    Some((_, vertices)) => moved_corner(vertices, index, ctx.snapped(pointer, None, std::slice::from_ref(&id), &[]).point),
                    None => None,
                };
                boundary.and_then(|boundary| set_outline(ctx.snapshot, &id, boundary)).map_or_else(Step::default, |mutation| Step::write(ctx, mutation))
            }
            Mode::Edge { id, index, from, insert, .. } => {
                if dist(from, pointer.at) <= DRAG_PIXELS * pointer.tolerance && !insert {
                    return Step::default();
                }
                let to = ctx.snapped(pointer, Some(from), std::slice::from_ref(&id), &[]).point;
                let boundary = outline_of(ctx.snapshot, &id).and_then(|(_, vertices)| if insert { inserted_corner(vertices, index, to) } else { shifted_edge(vertices, index, [to[0] - from[0], to[1] - from[1]]) });
                boundary.and_then(|boundary| set_outline(ctx.snapshot, &id, boundary)).map_or_else(Step::default, |mutation| Step::write(ctx, mutation))
            }
            Mode::ColumnEnd { id, upper, .. } => level_of(ctx, &id, pointer.at).and_then(|to| dragged_column(ctx.snapshot, ctx.inference, &id, upper, to)).map_or_else(Step::default, |mutation| Step::write(ctx, mutation)),
            Mode::Route { id, index, .. } => {
                let to = ctx.snapped(pointer, None, &[], &[]).point;
                dragged_route(ctx.snapshot, &id, index, to).map_or_else(Step::default, |mutation| Step::write(ctx, mutation))
            }
            Mode::Drag { ids, origin, base, dragging, free, release, .. } => {
                if !dragging && dist(origin, pointer.at) <= DRAG_PIXELS * pointer.tolerance {
                    return Step { pick: release, ..Step::default() };
                }
                let to = travel(ctx, pointer, base, &ids, free);
                Self::drop_elements(ctx, ids, [to[0] - base[0], to[1] - base[1]], pointer.modifiers.copies())
            }
            Mode::Sliding { id, from, origin, lift, release, .. } => {
                if dist(origin, pointer.at) <= DRAG_PIXELS * pointer.tolerance {
                    return Step { pick: release, ..Step::default() };
                }
                match self.slide(ctx, &id, &from, [pointer.at[0] + lift[0], pointer.at[1] + lift[1]], reach) {
                    Some((host, offset, _, true)) if pointer.modifiers.copies() => {
                        let Some(mut opening) = ctx.snapshot.openings.get(&id).cloned() else { return Step::default() };
                        (opening.host, opening.offset) = (host.host, offset);
                        create_step(ctx, opening)
                    }
                    Some((_, _, mutation, true)) => Step::write(ctx, mutation),
                    Some((_, _, _, false)) | None => Step::default(),
                }
            }
            Mode::Height { storey, origin, release, .. } => {
                if (pointer.at[1] - origin).abs() <= DRAG_PIXELS * pointer.tolerance {
                    let enter = release.as_ref().and_then(|pick| leaving(ctx, pick.targets.first().map(|(_, id)| id.as_str())));
                    return Step { enter, pick: release, ..Step::default() };
                }
                let (Some(level), Some(row)) = (ctx.inference.storey_levels.get(&storey), ctx.snapshot.storeys.get(&storey)) else { return Step::default() };
                let height = (((pointer.at[1] - level.elevation) / HEIGHT_STEP).round() * HEIGHT_STEP).max(HEIGHT_MINIMUM);
                if (height - row.height).abs() < 1e-9 {
                    return Step::default();
                }
                Step::write(ctx, ModelMutation::SetStoreyHeight(semio_s_artifact_bim_model_mut_any_2::standards::v1::subsets::any::schema::mutations::set_storey_height::SetStoreyHeight { id: storey, height }))
            }
        }
    }
}

impl Tool for Select {
    fn event(&mut self, ctx: &mut ToolContext<'_>, event: &ToolEvent) -> Step {
        match event {
            ToolEvent::Down(pointer) => {
                self.mode = Mode::Idle;
                self.focus = None;
                self.hover = None;
                self.down(ctx, pointer)
            }
            ToolEvent::Move(pointer) => {
                match &mut self.mode {
                    Mode::Marquee { current, .. } => *current = pointer.at,
                    Mode::Sliding { current, lift, .. } => *current = [pointer.at[0] + lift[0], pointer.at[1] + lift[1]],
                    Mode::Drag { ids, origin, base, current, copy, dragging, free, .. } => {
                        *dragging |= dist(*origin, pointer.at) > DRAG_PIXELS * pointer.tolerance;
                        *copy = pointer.modifiers.copies();
                        if *dragging {
                            *current = travel(ctx, pointer, *base, ids, *free);
                        }
                    }
                    Mode::Handle { wall, kind, current } => {
                        *current = if *kind == HandleKind::Curve { pointer.at } else { ctx.snapped(pointer, fixed_end(ctx.snapshot, wall, *kind), std::slice::from_ref(wall), &[]).point };
                    }
                    Mode::Vertex { id, current, .. } => *current = ctx.snapped(pointer, None, std::slice::from_ref(id), &[]).point,
                    Mode::Edge { id, from, current, .. } => *current = ctx.snapped(pointer, Some(*from), std::slice::from_ref(id), &[]).point,
                    Mode::ColumnEnd { id, value, .. } => *value = level_of(ctx, id, pointer.at).unwrap_or(*value),
                    Mode::Route { current, .. } => *current = ctx.snapped(pointer, None, &[], &[]).point,
                    Mode::Height { value, .. } => *value = pointer.at[1],
                    Mode::Idle => self.hover = matches!(ctx.surface, Surface::Plan { .. } | Surface::Section { .. }).then(|| ctx.pick_shown(pointer.at, pointer.tolerance * PICK_PIXELS).or_else(|| under(ctx, pointer.at, pointer.modifiers.merge()))).flatten(),
                }
                Step::default()
            }
            ToolEvent::Up(pointer) => self.release(ctx, pointer),
            ToolEvent::Escape if self.mode == Mode::Idle && ctx.snapshot.groups.contains_key(ctx.entered) => {
                self.focus = None;
                let shown = ctx.shown();
                let targets = ctx.snapshot.groups.get(ctx.entered).map(|group| group.members.iter().filter(|member| shown.element(member)).filter_map(|member| target_of(ctx, member)).collect()).unwrap_or_default();
                Step { enter: Some(String::new()), ..Step::select(targets, "replace") }
            }
            ToolEvent::Escape | ToolEvent::Lost => {
                let deselect = matches!(event, ToolEvent::Escape) && self.mode == Mode::Idle && !ctx.selected.is_empty();
                self.mode = Mode::Idle;
                self.focus = None;
                self.hover = None;
                if deselect { Step::select(Vec::new(), "replace") } else { Step::default() }
            }
            ToolEvent::Double(pointer) => {
                if let Some((element, at)) = semio_s_artifact_bim_model_coordination::editor::bim::gestures::text::under(ctx, pointer.at, pointer.tolerance) {
                    self.mode = Mode::Idle;
                    return semio_s_artifact_bim_model_coordination::editor::bim::gestures::text::open(ctx, &element, at);
                }
                let hit = ctx.pick_shown(pointer.at, pointer.tolerance * PICK_PIXELS);
                let inside = hit.as_deref().and_then(|id| Some((group_of(ctx.snapshot, id)?.to_string(), target_of(ctx, id)?)));
                match inside.filter(|(group, _)| group.as_str() != ctx.entered) {
                    Some((group, target)) => {
                        self.mode = Mode::Idle;
                        Step { enter: Some(group), ..Step::select(vec![target], "replace") }
                    }
                    None => Step::default(),
                }
            }
            ToolEvent::Finish => Step::default(),
        }
    }

    fn anchor(&self) -> Option<P> {
        match &self.mode {
            Mode::Drag { base, dragging: true, .. } => Some(*base),
            Mode::Route { from, .. } => Some(*from),
            _ => None,
        }
    }

    fn fields(&self) -> &'static [Field] {
        if matches!(self.mode, Mode::Route { turn: true, .. }) {
            &[Field::Angle]
        } else {
            &[Field::Length, Field::Angle]
        }
    }

    fn dragging(&self) -> bool {
        matches!(self.mode, Mode::Route { .. } | Mode::Drag { dragging: true, .. })
    }

    fn busy(&self) -> bool {
        self.mode != Mode::Idle
    }

    fn stage(&self) -> u8 {
        u8::from(self.anchor().is_some())
    }

    fn key(&mut self, ctx: &mut ToolContext<'_>, key: GestureKey) -> Option<Step> {
        if !matches!(key, GestureKey::Next | GestureKey::Previous) || selected_opening(ctx.snapshot, ctx.selected).is_none() {
            return None;
        }
        self.focus = Some(self.focus.is_some_and(|far| !far));
        Some(Step::default())
    }

    fn line(&mut self, ctx: &mut ToolContext<'_>, line: &str) -> Option<Step> {
        let distance = semio_s_artifact_bim_model_coordination::editor::bim::gestures::typed::number(line)?;
        if let Mode::ColumnEnd { id, upper, .. } = &self.mode {
            let (base, top) = column_span(ctx.snapshot, ctx.inference, id)?;
            if distance < HEIGHT_STEP {
                return Some(Step::refuse(semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::REJECTED));
            }
            let mutation = raised_column(ctx.snapshot, id, *upper, if *upper { base + distance - top } else { top - distance - base });
            self.mode = Mode::Idle;
            return Some(mutation.map_or_else(Step::default, |mutation| Step::write(ctx, mutation)));
        }
        if let Mode::Height { storey, .. } = &self.mode {
            if distance < HEIGHT_MINIMUM {
                return Some(Step::refuse(semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::REJECTED));
            }
            let (id, held) = (storey.clone(), ctx.snapshot.storeys.get(storey)?.height);
            self.mode = Mode::Idle;
            if (distance - held).abs() < 1e-9 {
                return Some(Step::default());
            }
            return Some(Step::write(ctx, ModelMutation::SetStoreyHeight(semio_s_artifact_bim_model_mut_any_2::standards::v1::subsets::any::schema::mutations::set_storey_height::SetStoreyHeight { id, height: distance })));
        }
        if !matches!(self.mode, Mode::Idle | Mode::Sliding { .. }) {
            return None;
        }
        let (id, opening, host, width) = selected_opening(ctx.snapshot, ctx.selected)?;
        let offset = offset_at_distance(host.length, width, distance, self.focus.unwrap_or(false));
        if placement_issue(ctx.snapshot, Some(id), &opening.host, host.length, offset, width).is_some() {
            return Some(Step::refuse(semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::REJECTED));
        }
        let mutation = ModelMutation::MoveOpening(semio_s_artifact_bim_model_mut_any_79::standards::v1::subsets::any::schema::mutations::move_opening::MoveOpening { id: id.clone(), offset, host: None });
        self.mode = Mode::Idle;
        Some(Step::write(ctx, mutation))
    }

    fn preview(&self, ctx: &ToolContext<'_>) -> Preview {
        let mut marks = Vec::new();
        match &self.mode {
            Mode::Idle => {
                if let Some(id) = self.hover.as_deref().filter(|id| !ctx.selected.iter().any(|selected| selected == id)) {
                    marks.extend(hover_marks(ctx, id));
                }
                if let Some((far, (_, opening, host, width))) = self.focus.zip(selected_opening(ctx.snapshot, ctx.selected)) {
                    let jamb = opening.offset + if far { width } else { -width } / 2.0;
                    let (at, tangent) = (axis_point_at(&host.axis, jamb), axis_tangent_at(&host.axis, jamb));
                    let end = axis_point_at(&host.axis, if far { host.length } else { 0.0 });
                    marks.push(Mark::path(&[at, end], false, Style::Guide));
                    marks.push(Mark::dot([at[0] - tangent[1] * host.thickness, at[1] + tangent[0] * host.thickness], Style::Handle));
                }
            }
            Mode::Marquee { start, current, .. } => {
                let rect = in_marquee(*start, *current);
                let style = if current[0] < start[0] { Style::Selection } else { Style::Ghost };
                marks.push(Mark::path(&[[rect[0], rect[1]], [rect[2], rect[1]], [rect[2], rect[3]], [rect[0], rect[3]]], true, style));
            }
            Mode::Drag { ids, base, current, copy, dragging, .. } => {
                if *dragging {
                    let vector = [current[0] - base[0], current[1] - base[1]];
                    marks.extend(ghost(ctx, ids, &|p| translate(p, vector)));
                    marks.push(Mark::path(&[*base, *current], false, Style::Guide));
                    marks.push(length_label(*base, *current));
                    if *copy {
                        marks.push(Mark::label(*current, "+".to_string()));
                    }
                }
            }
            Mode::Handle { wall, kind, current } => {
                if let Some(axis) = dragged_axis(ctx.snapshot, wall, *kind, *current) {
                    let (start, end) = axis_ends(&axis);
                    marks.push(Mark::path(&flatten(start, end, semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::axis_bulge(&axis), FLATTEN_TOLERANCE), false, Style::Ghost));
                    marks.push(Mark::dot(*current, Style::Handle));
                }
            }
            Mode::Vertex { id, index, current, .. } => {
                if let Some(ring) = outline_of(ctx.snapshot, id).and_then(|(_, vertices)| moved_corner(vertices, *index, *current)) {
                    marks.push(Mark::path(&ring_points(&ring), true, Style::Ghost));
                    marks.push(Mark::dot(*current, Style::Handle));
                }
            }
            Mode::Edge { id, index, from, current, insert } => {
                let ring = outline_of(ctx.snapshot, id).and_then(|(_, vertices)| if *insert { inserted_corner(vertices, *index, *current) } else { shifted_edge(vertices, *index, [current[0] - from[0], current[1] - from[1]]) });
                if let Some(ring) = ring {
                    marks.push(Mark::path(&ring_points(&ring), true, Style::Ghost));
                    marks.push(Mark::dot(*current, Style::Handle));
                    marks.push(length_label(*from, *current));
                }
            }
            Mode::ColumnEnd { id, upper, value } => {
                if let Some((base, top)) = column_span(ctx.snapshot, ctx.inference, id) {
                    let (low, high) = if *upper { (base, *value) } else { (*value, top) };
                    if let Surface::Section { start, end } = &ctx.surface {
                        if let Some((_, along, ..)) = column_ends(ctx.snapshot, ctx.inference, std::slice::from_ref(id), *start, *end) {
                            marks.push(Mark::path(&[[along, low], [along, high]], false, Style::Ghost));
                            marks.push(length_label([along, low], [along, high]));
                        }
                    } else if let Some(column) = ctx.snapshot.columns.get(id) {
                        let at = from_point2(column.position);
                        marks.push(Mark::post(at, low, high, Style::Ghost));
                        marks.push(Mark::label(at, format!("{:.2} m", high - low)));
                    }
                }
            }
            Mode::Route { id, index, current, .. } => {
                if let Some((_, mut vertices)) = route_handles(ctx.snapshot, std::slice::from_ref(id)).filter(|(_, vertices)| *index < vertices.len()) {
                    vertices[*index] = *current;
                    marks.push(Mark::path(&vertices, false, Style::Ghost));
                    marks.push(Mark::dot(*current, Style::Handle));
                }
            }
            Mode::Sliding { id, from, current, reach, .. } => {
                if let Some((host, offset, _, fits)) = self.slide(ctx, id, from, *current, *reach) {
                    let width = ctx.snapshot.openings.get(id).and_then(|opening| width_of(ctx.snapshot, opening)).unwrap_or_default();
                    marks.push(Mark::path(&cut_outline(&host, offset, width), true, if fits { Style::Ghost } else { Style::Warning }));
                }
            }
            Mode::Height { storey, value, .. } => {
                if let (Some(level), Some(length)) = (ctx.inference.storey_levels.get(storey), section_length(ctx)) {
                    let height = (((value - level.elevation) / HEIGHT_STEP).round() * HEIGHT_STEP).max(HEIGHT_MINIMUM);
                    let top = level.elevation + height;
                    marks.push(Mark::path(&[[-SECTION_REACH, top], [length + SECTION_REACH, top]], false, Style::Ghost));
                    marks.push(length_label([-SECTION_REACH, level.elevation], [-SECTION_REACH, top]));
                }
            }
        }
        Preview::of(marks)
    }
}

fn ring_points(ring: &[Vertex]) -> Vec<P> {
    ring.iter().map(|vertex| from_point2(vertex.point)).collect()
}

fn section_length(ctx: &ToolContext<'_>) -> Option<f64> {
    match &ctx.surface {
        semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::Surface::Section { start, end } => Some(dist(*start, *end)),
        _ => None,
    }
}


