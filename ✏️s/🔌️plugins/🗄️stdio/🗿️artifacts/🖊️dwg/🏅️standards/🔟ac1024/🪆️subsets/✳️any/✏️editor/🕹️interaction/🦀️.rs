//! 🕹️ The gesture and command engine of the DWG editor: one pure step from `(drawing, scene, selection, session, action)` to the next
//! session, the granular mutations of one undo step, a selection change and host requests. World coordinates, y up.
//! [Object snap and tracking](https://en.wikipedia.org/wiki/Computer-aided_design)

use crate::editor::dwg_ac1024::{command_line, input, panels, shapes};
use crate::editor::dwg_ac1024::command_line::DwgTyped;
use crate::editor::dwg_ac1024::session::DwgSession;
use crate::viewer::dwg_ac1024::canvas;
use semio_framework_value::DslValue;
use semio_s_artifact_stdio_dwg_edits::geometry::{carrier_intersections, circle_circle, circle_through, line_circle, Piece};
use semio_s_artifact_stdio_dwg_edits::*;
use semio_s_artifact_stdio_dwg_mutations::standards::v_ac1024::subsets::any::schema::mutations::DwgMutation;
use semio_s_artifact_stdio_dwg_scene::{DwgScene, DwgSnapKind, DwgSnapKinds};
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::DwgSnapshot;
use semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObjectBody;
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgEntityBody;
use std::collections::{BTreeSet, HashMap};

/// 🖱️ Screen pixels within which a click picks and a snap attracts.
pub const PICK_PIXELS: f64 = 8.0;
/// 💾️ The explicit decision to write a DWG copy that lacks the content the file held but the reader did not load.
pub const SAVE_COPY_ACTION: &str = "save-copy-without-missing-content";
/// ✋️ Screen pixels a press may travel before it is a drag.
pub const DRAG_PIXELS: f64 = 4.0;
/// 🧮️ The most selected objects whose grips are offered.
pub const GRIP_LIMIT: usize = 64;

/// 🔁️ Tools that change objects chosen before their first point.
pub const MODIFY_TOOLS: &[&str] = &["move", "copy", "rotate", "scale", "mirror", "align"];

/// 🧰️ All drawing, navigation and measurement modes in rail order.
pub const TOOLS: &[&str] = &[
    "select", "pan", "zoom-window", "line", "polyline", "rectangle", "polygon", "circle", "arc", "ellipse", "spline", "point", "text", "mtext", "hatch", "leader", "insert", "dimension-linear", "dimension-aligned", "dimension-angular", "dimension-radius", "dimension-diameter",
    "move", "copy", "rotate", "scale", "mirror", "offset", "trim", "extend", "fillet", "chamfer", "break", "align", "measure-distance", "measure-area", "measure-angle",
];

/// 🧭️ What the engine reads besides the session.
pub struct DwgToolContext<'a> {
    pub snapshot: &'a DwgSnapshot,
    pub scene: &'a DwgScene,
    pub selection: &'a [u64],
}

/// 🔀️ How a selection change merges into the current selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DwgMerge {
    Replace,
    Additive,
    Toggle,
}

/// 📮️ What only the host can do.
#[derive(Clone, Debug, PartialEq)]
pub enum DwgHostRequest {
    ArmTool(&'static str),
    Download { filename: &'static str, media_type: &'static str, data: String, encoding: Option<&'static str> },
}

/// 📤️ The result of one step.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DwgOutcome {
    pub mutations: Vec<DwgMutation>,
    pub selection: Option<(DwgMerge, Vec<u64>)>,
    pub requests: Vec<DwgHostRequest>,
}

/// 🚨️ Why a step was refused.
#[derive(Debug, PartialEq)]
pub enum DwgEditorFault {
    Edit(DwgEditFault),
    Input,
    Export(String),
    Action(String),
    /// 🚫️ A refusal of the editor itself, named by its notice key.
    Refused(&'static str),
}

impl From<DwgEditFault> for DwgEditorFault {
    fn from(fault: DwgEditFault) -> Self {
        Self::Edit(fault)
    }
}

type Step = Result<DwgOutcome, DwgEditorFault>;

/// 🧾️ Reads action arguments.
pub struct DwgArgs<'a>(pub Option<&'a DslValue>);

impl DwgArgs<'_> {
    pub fn value(&self, key: &str) -> Option<&DslValue> {
        self.0.and_then(|args| args.get(key))
    }
    /// ⌨️ `key`, else the `value` a panel entry commits.
    fn entered(&self, key: &str) -> Option<&DslValue> {
        self.value(key).or_else(|| self.value("value"))
    }
    pub fn number(&self, key: &str) -> Option<f64> {
        let value = self.entered(key)?;
        value.as_f64().or_else(|| value.as_str().and_then(|text| text.trim().parse().ok())).filter(|number: &f64| number.is_finite())
    }
    pub fn text(&self, key: &str) -> Option<&str> {
        self.entered(key)?.as_str()
    }
    pub fn flag(&self, key: &str) -> bool {
        self.value(key).is_some_and(|value| value.as_bool() == Some(true) || value.as_str() == Some("true"))
    }
    pub fn handle(&self, key: &str) -> Option<u64> {
        let value = self.value(key)?;
        value.as_u64().or_else(|| value.as_str().and_then(|text| text.parse().ok()))
    }
}

/// 🗺️ The edit space of the session.
pub fn edit_space(session: &DwgSession) -> DwgEditSpace {
    if session.space == 0 { DwgEditSpace::Model } else { DwgEditSpace::Layout(session.space) }
}

/// 📏️ World units per screen pixel times `pixels`.
pub fn tolerance(session: &DwgSession, pixels: f64) -> f64 {
    pixels / session.zoom()
}

/// 🔲️ The adaptive grid spacing: a power of ten between 10 and 100 screen pixels.
pub fn grid_spacing(zoom: f64) -> f64 {
    10f64.powf((10.0 / zoom.max(1e-12)).log10().ceil())
}

#[path = "🎨️current/🦀️.rs"]
mod current;
#[path = "🎬️commands/🦀️.rs"]
mod commands;

pub use commands::{color_text, command, exported, find_text, linetype_text, lineweight_text, parse_color, parse_linetype, parse_lineweight, parse_property, similar};

/// 🧺️ Whether a modify tool is still collecting its objects: nothing was selected when it got its first input.
pub fn selecting(session: &DwgSession, selection: &[u64]) -> bool {
    MODIFY_TOOLS.contains(&session.tool()) && session.points.is_empty() && (session.selecting || selection.is_empty())
}

/// ⏳️ Whether a tool is in the middle of something that Enter or the secondary button finishes.
pub fn busy(session: &DwgSession) -> bool {
    !matches!(session.tool(), "select" | "pan") && (!session.points.is_empty() || session.selecting)
}

/// 🧲️ The point a raw pointer position stands for under the object snap, grid snap, ortho and polar aids, and the snap's name.
pub fn aim(context: &DwgToolContext<'_>, session: &DwgSession, raw: [f64; 2]) -> ([f64; 2], &'static str) {
    let tool = session.tool();
    let from = session.points.last().copied();
    if (tool == "select" && session.grip_object == 0) || tool == "pan" || selecting(session, context.selection) { return (raw, ""); }
    let mut kinds = if session.osnap { DwgSnapKinds { nearest: false, ..DwgSnapKinds::all() } } else { DwgSnapKinds::default() };
    kinds.grid = session.snap_grid.then(|| grid_spacing(session.zoom()));
    if let Some(snap) = context.scene.snap(raw, tolerance(session, PICK_PIXELS), kinds, from) {
        return (snap.point, snap_name(snap.kind));
    }
    match from {
        Some(from) if session.ortho => (input::ortho(from, raw), "ortho"),
        Some(from) if session.polar => input::polar(from, raw, 45.0, tolerance(session, PICK_PIXELS)).map_or((raw, ""), |point| (point, "polar")),
        _ => (raw, ""),
    }
}

fn snap_name(kind: DwgSnapKind) -> &'static str {
    match kind {
        DwgSnapKind::Endpoint => "endpoint",
        DwgSnapKind::Midpoint => "midpoint",
        DwgSnapKind::Center => "center",
        DwgSnapKind::Quadrant => "quadrant",
        DwgSnapKind::Intersection => "intersection",
        DwgSnapKind::Perpendicular => "perpendicular",
        DwgSnapKind::Tangent => "tangent",
        DwgSnapKind::Nearest => "nearest",
        DwgSnapKind::Node => "node",
        DwgSnapKind::Insertion => "insertion",
        DwgSnapKind::Grid => "grid",
    }
}

/// 🎯️ Every selectable handle of the scene, in draw order.
pub fn selectable(scene: &DwgScene) -> Vec<u64> {
    let mut seen = BTreeSet::new();
    scene.items().iter().filter(|item| item.handle != 0).map(|item| item.handle).filter(|handle| seen.insert(*handle)).collect()
}

fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn angle_of(from: [f64; 2], to: [f64; 2]) -> f64 {
    (to[1] - from[1]).atan2(to[0] - from[0])
}

/// 🔢️ A world coordinate as the readouts print it.
pub fn format_number(value: f64) -> String {
    let text = format!("{value:.4}");
    let trimmed = text.trim_end_matches('0').trim_end_matches('.');
    if trimmed == "-0" { "0".into() } else { trimmed.into() }
}

fn applied(edit: DwgEdit) -> DwgOutcome {
    let selection = (!edit.selection.is_empty()).then(|| (DwgMerge::Replace, edit.selection));
    DwgOutcome { mutations: edit.mutations, selection, requests: Vec::new() }
}

/// 🆕️ The outcome of a creation: the new objects get the current colour, linetype, lineweight and dimension properties.
fn drawn(context: &DwgToolContext<'_>, session: &DwgSession, mut edit: DwgEdit) -> Result<DwgOutcome, DwgEditorFault> {
    current::apply(context.snapshot, session, &mut edit)?;
    Ok(applied(edit))
}

fn select(merge: DwgMerge, handles: Vec<u64>) -> Step {
    Ok(DwgOutcome { selection: Some((merge, handles)), ..DwgOutcome::default() })
}

fn arm(tool: &'static str) -> Step {
    Ok(DwgOutcome { requests: vec![DwgHostRequest::ArmTool(tool)], ..DwgOutcome::default() })
}

fn current_selection<'a>(context: &DwgToolContext<'a>) -> Result<&'a [u64], DwgEditorFault> {
    if context.selection.is_empty() { Err(DwgEditFault::EmptySelection.into()) } else { Ok(context.selection) }
}

fn locked(context: &DwgToolContext<'_>, handle: u64) -> bool {
    context.scene.items_of(handle).iter().any(|item| item.locked)
}

/// 🔓️ The selection without the objects on locked layers; how many were left out is told to the user.
fn unlocked(context: &DwgToolContext<'_>, session: &mut DwgSession) -> Result<Vec<u64>, DwgEditorFault> {
    let chosen = current_selection(context)?;
    let free: Vec<u64> = chosen.iter().copied().filter(|&handle| !locked(context, handle)).collect();
    if free.is_empty() { return Err(DwgEditFault::LockedLayer.into()); }
    if free.len() < chosen.len() { session.tell("locked-skipped", chosen.len() - free.len()); }
    Ok(free)
}

/// 🖱️ A press of the primary button.
pub fn pointer_down(context: &DwgToolContext<'_>, session: &mut DwgSession, raw: [f64; 2]) -> Step {
    if session.input_open {
        if matches!(session.prompt.as_str(), "height" | "text" | "mtext") { session.points.clear(); }
        session.close_entry();
    }
    session.notice.clear();
    if session.tool() == "select" && context.selection.len() <= GRIP_LIMIT {
        let reach = tolerance(session, PICK_PIXELS);
        for &handle in context.selection {
            if let Some(index) = context.scene.grips(handle).iter().position(|grip| distance(grip.point, raw) <= reach) {
                session.grip_object = handle;
                session.grip_index = index as u32;
                session.points = vec![context.scene.grips(handle)[index].point];
                break;
            }
        }
    }
    session.press = Some(raw);
    session.cursor = Some(raw);
    Ok(DwgOutcome::default())
}

/// 🫳️ A pointer move: only the session changes.
pub fn pointer_move(context: &DwgToolContext<'_>, session: &mut DwgSession, raw: [f64; 2]) -> Step {
    let (point, snap) = aim(context, session, raw);
    session.cursor = Some(point);
    session.snap = snap.into();
    let picks = match session.tool() {
        "select" => session.press.is_none(),
        "trim" | "extend" | "offset" | "fillet" | "chamfer" | "break" | "dimension-radius" | "dimension-diameter" => true,
        _ => selecting(session, context.selection),
    };
    session.hover = if picks { pick_one(context, session, raw).unwrap_or(0) } else { 0 };
    Ok(DwgOutcome::default())
}

/// 🆙️ A release of the primary button.
pub fn pointer_up(context: &DwgToolContext<'_>, session: &mut DwgSession, raw: [f64; 2], shift: bool, cancelled: bool) -> Step {
    let press = session.press.take();
    if cancelled || press.is_none() {
        session.grip_object = 0;
        if session.tool() == "select" { session.points.clear(); }
        return Ok(DwgOutcome::default());
    }
    if session.tool() == "pan" { return Ok(DwgOutcome::default()); }
    let dragged = press.is_some_and(|press| distance(press, raw) > tolerance(session, DRAG_PIXELS));
    let (point, _) = aim(context, session, raw);
    session.cursor = Some(point);
    let window = |press: [f64; 2]| {
        let rect = [press[0].min(raw[0]), press[1].min(raw[1]), press[0].max(raw[0]), press[1].max(raw[1])];
        context.scene.region(rect, raw[0] < press[0]).into_iter().filter(|handle| *handle != 0).collect::<Vec<_>>()
    };
    if session.tool() == "select" {
        if session.grip_object != 0 {
            let (handle, index) = (std::mem::take(&mut session.grip_object), session.grip_index as usize);
            session.points.clear();
            if !dragged { return select(DwgMerge::Replace, context.selection.to_vec()); }
            let grip = context.scene.grips(handle).get(index).map(|grip| edit_grip(grip.kind)).ok_or(DwgEditFault::MissingObject)?;
            let mut outcome = applied(move_grip(&context.snapshot.drawing, &context.snapshot.header, handle, grip, point)?);
            outcome.selection = None;
            return Ok(outcome);
        }
        let merge = if shift { DwgMerge::Toggle } else { DwgMerge::Replace };
        if let (true, Some(press)) = (dragged, press) {
            return select(if shift { DwgMerge::Additive } else { DwgMerge::Replace }, window(press));
        }
        return select(merge, pick_one(context, session, raw).into_iter().collect());
    }
    if selecting(session, context.selection) {
        session.selecting = true;
        session.notice.clear();
        if let (true, Some(press)) = (dragged, press) { return select(DwgMerge::Additive, window(press)); }
        return select(if shift { DwgMerge::Toggle } else { DwgMerge::Additive }, pick_one(context, session, raw).into_iter().collect());
    }
    if dragged && session.points.is_empty() && session.tool() == "zoom-window" {
        if let Some(press) = press { session.points.push(press); }
    } else if dragged && session.points.is_empty() && matches!(session.tool(), "line" | "rectangle" | "circle") {
        if let Some(press) = press { let start = aim(context, session, press).0; session.points.push(start); }
    }
    commit_point(context, session, point)
}

fn edit_grip(kind: semio_s_artifact_stdio_dwg_scene::DwgGripKind) -> DwgEditGrip {
    use semio_s_artifact_stdio_dwg_scene::DwgGripKind as Grip;
    match kind {
        Grip::Vertex(at) => DwgEditGrip::Vertex(at),
        Grip::Midpoint(at) => DwgEditGrip::Midpoint(at),
        Grip::Center => DwgEditGrip::Center,
        Grip::Quadrant(at) => DwgEditGrip::Quadrant(at),
        Grip::Insertion => DwgEditGrip::Insertion,
        Grip::Control(at) => DwgEditGrip::Control(at),
        Grip::Node => DwgEditGrip::Node,
    }
}

fn pick_one(context: &DwgToolContext<'_>, session: &DwgSession, at: [f64; 2]) -> Option<u64> {
    context.scene.pick(at, tolerance(session, PICK_PIXELS)).filter(|handle| *handle != 0)
}

/// 🧩️ The entity body of an object.
pub fn body_of(snapshot: &DwgSnapshot, handle: u64) -> Option<&DwgEntityBody> {
    match snapshot.drawing.objects.iter().find(|object| object.handle == handle)?.body.as_ref()? {
        DwgLogicalObjectBody::Entity(body) => Some(body),
        _ => None,
    }
}

/// 📏️ The text a dimension shows instead of its measurement; `None` for what is no dimension.
pub fn dimension_text(body: &DwgEntityBody) -> Option<String> {
    current::dimension(body).map(|dimension| dimension.user_text.clone())
}

/// 🌙️ The bulge of the arc from the last of `points` to `to` that leaves tangentially to the segment before it (east for the
/// first one); `None` when `to` lies straight behind.
pub fn tangent_bulge(points: &[[f64; 2]], bulges: &[f64], to: [f64; 2]) -> Option<f64> {
    let from = *points.last()?;
    let heading = if points.len() < 2 { 0.0 } else { angle_of(points[points.len() - 2], from) + 2.0 * bulges.get(points.len() - 2).copied().unwrap_or(0.0).atan() };
    let turn = (angle_of(from, to) - heading + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
    (turn.abs() < std::f64::consts::PI - 1e-6).then(|| (turn / 2.0).tan())
}

/// ⭕️ The centre of the circle of `radius` that touches the carriers of `first` and `second` nearest to where they were picked.
pub fn tangent_center(first: &Piece, first_pick: [f64; 2], second: &Piece, second_pick: [f64; 2], radius: f64) -> Option<[f64; 2]> {
    let loci = |piece: &Piece| -> Vec<Piece> {
        match piece.circle() {
            Some((center, around, ..)) => [around + radius, (around - radius).abs()].into_iter().filter(|radius| *radius > 0.0).map(|radius| Piece::arc(center, radius, 0.0, std::f64::consts::PI)).collect(),
            None => {
                let length = distance(piece.a, piece.b).max(1e-12);
                let normal = [-(piece.b[1] - piece.a[1]) / length * radius, (piece.b[0] - piece.a[0]) / length * radius];
                [1.0, -1.0].map(|side| Piece::line([piece.a[0] + side * normal[0], piece.a[1] + side * normal[1]], [piece.b[0] + side * normal[0], piece.b[1] + side * normal[1]])).to_vec()
            }
        }
    };
    let meet = |a: &Piece, b: &Piece| match (a.circle(), b.circle()) {
        (Some((c1, r1, ..)), Some((c2, r2, ..))) => circle_circle(c1, r1, c2, r2),
        (Some((center, around, ..)), None) => line_circle(b.a, b.b, center, around),
        (None, Some((center, around, ..))) => line_circle(a.a, a.b, center, around),
        (None, None) => carrier_intersections(a, b),
    };
    let seconds = loci(second);
    loci(first).iter().flat_map(|a| seconds.iter().flat_map(move |b| meet(a, b))).min_by(|a, b| (distance(*a, first_pick) + distance(*a, second_pick)).total_cmp(&(distance(*b, first_pick) + distance(*b, second_pick))))
}

/// 🧱️ The boundary loops of a hatch around `at`: the smallest closed object holding it, then the closed objects inside that.
pub fn boundaries_at(context: &DwgToolContext<'_>, at: [f64; 2]) -> Option<Vec<Vec<DwgEditVertex>>> {
    let outlines = closed_outlines(context, &selectable(context.scene));
    let (outer_handle, outer) = outlines.iter().filter(|(_, outline)| outline.contains(at)).min_by(|a, b| a.1.area().total_cmp(&b.1.area()))?;
    let mut loops = vec![outer.boundary()?];
    loops.extend(outlines.iter().filter(|(handle, inner)| handle != outer_handle && !inner.contains(at) && inner.area() < outer.area() && outer.contains(inner.start())).filter_map(|(_, inner)| inner.boundary()));
    Some(loops)
}

fn closed_outlines(context: &DwgToolContext<'_>, handles: &[u64]) -> Vec<(u64, shapes::DwgOutline)> {
    let wanted: BTreeSet<u64> = handles.iter().copied().collect();
    context.snapshot.drawing.objects.iter().filter(|object| wanted.contains(&object.handle)).filter_map(|object| match object.body.as_ref()? {
        DwgLogicalObjectBody::Entity(body) => Some((object.handle, shapes::outline(body)?)),
        _ => None,
    }).filter(|(_, outline)| outline.boundary().is_some()).collect()
}

/// ▨️ The pattern the hatch options describe, `None` for a solid fill.
fn pattern(session: &DwgSession) -> Option<(f64, f64)> {
    session.options.hatch_patterned.then(|| (session.options.hatch_angle.to_radians(), session.options.hatch_spacing))
}

fn hatch(context: &DwgToolContext<'_>, session: &DwgSession, loops: &[Vec<DwgEditVertex>]) -> Step {
    let edit = create_hatch(&context.snapshot.drawing, &context.snapshot.header, edit_space(session), loops, pattern(session))?;
    drawn(context, session, edit)
}

fn refused(fault: DwgEditFault, key: &'static str) -> DwgEditorFault {
    if fault == DwgEditFault::NoIntersection { DwgEditorFault::Refused(key) } else { fault.into() }
}

/// 📌️ Adds one aimed point to the armed tool and runs the tool when it has enough.
pub fn commit_point(context: &DwgToolContext<'_>, session: &mut DwgSession, point: [f64; 2]) -> Step {
    let (drawing, header, space) = (&context.snapshot.drawing, &context.snapshot.header, edit_space(session));
    let tool = session.tool().to_string();
    session.close_entry();
    session.notice.clear();
    match tool.as_str() {
        "trim" | "extend" => {
            let key = if tool == "trim" { "nothing-to-trim" } else { "nothing-to-extend" };
            let target = pick_one(context, session, point).ok_or(DwgEditorFault::Refused(key))?;
            let others: Vec<u64> = context.selection.iter().copied().filter(|handle| *handle != target).collect();
            let edit = if tool == "trim" { trim_entity(drawing, header, target, &others, point) } else { extend_entity(drawing, header, target, &others, point) }.map_err(|fault| refused(fault, key))?;
            let mut outcome = applied(edit);
            outcome.selection = None;
            return Ok(outcome);
        }
        "offset" => {
            if session.points.is_empty() {
                let handle = pick_one(context, session, point).ok_or(DwgEditFault::MissingObject)?;
                session.points.push(point);
                return select(DwgMerge::Replace, vec![handle]);
            }
            session.points.clear();
            let &handle = current_selection(context)?.first().ok_or(DwgEditFault::EmptySelection)?;
            return drawn(context, session, offset_entity(drawing, header, handle, session.options.distance, point)?);
        }
        "fillet" | "chamfer" => {
            let handle = pick_one(context, session, point).ok_or(DwgEditFault::MissingObject)?;
            if session.points.is_empty() {
                session.points.push(point);
                return select(DwgMerge::Replace, vec![handle]);
            }
            let first_pick = session.points[0];
            session.points.clear();
            let &first = current_selection(context)?.first().ok_or(DwgEditFault::EmptySelection)?;
            let edit = if tool == "fillet" {
                fillet_entities(drawing, header, first, first_pick, handle, point, session.options.radius)?
            } else {
                let second = if session.options.distance2 > 0.0 { session.options.distance2 } else { session.options.distance };
                chamfer_entities(drawing, header, first, first_pick, handle, point, session.options.distance, second)?
            };
            return Ok(applied(edit));
        }
        "dimension-radius" | "dimension-diameter" => {
            if session.points.is_empty() {
                let handle = pick_one(context, session, point).ok_or(DwgEditFault::MissingObject)?;
                session.points.push(point);
                return select(DwgMerge::Replace, vec![handle]);
            }
            session.points.clear();
            let &target = current_selection(context)?.first().ok_or(DwgEditFault::EmptySelection)?;
            let create = if tool == "dimension-radius" { create_radius_dimension } else { create_diameter_dimension };
            return drawn(context, session, create(drawing, header, space, target, point)?);
        }
        "break" => {
            if session.points.is_empty() {
                let handle = pick_one(context, session, point).ok_or(DwgEditFault::MissingObject)?;
                session.points.push(point);
                return select(DwgMerge::Replace, vec![handle]);
            }
            let first = session.points[0];
            session.points.clear();
            let &handle = current_selection(context)?.first().ok_or(DwgEditFault::EmptySelection)?;
            return Ok(applied(break_entity(drawing, header, handle, first, point)?));
        }
        "text" => {
            session.points = vec![point];
            session.open_entry("height", format_number(session.options.height));
            return Ok(DwgOutcome::default());
        }
        "hatch" if session.points.is_empty() => {
            if let Some(loops) = boundaries_at(context, point) { return hatch(context, session, &loops); }
        }
        "circle" if session.options.circle_mode == "ttr" => {
            let handle = pick_one(context, session, point).ok_or(DwgEditFault::MissingObject)?;
            body_of(context.snapshot, handle).and_then(shapes::outline).ok_or(DwgEditFault::Unsupported)?;
            session.points.push(point);
            session.picks.push(handle);
            if session.picks.len() < 2 { return Ok(DwgOutcome::default()); }
            let (points, picks) = (std::mem::take(&mut session.points), std::mem::take(&mut session.picks));
            let piece = |index: usize| body_of(context.snapshot, picks[index]).and_then(shapes::outline).map(|outline| outline.nearest_piece(points[index])).ok_or(DwgEditFault::MissingObject);
            let radius = session.options.circle_radius;
            let center = tangent_center(&piece(0)?, points[0], &piece(1)?, points[1], radius).ok_or(DwgEditFault::NoIntersection)?;
            return drawn(context, session, create_circle(drawing, header, space, center, radius)?);
        }
        "insert" if panels::blocks(context.snapshot).is_empty() => {
            session.tell("no-blocks", 0);
            return arm("select");
        }
        _ => {}
    }
    if session.points.last().is_some_and(|last| distance(*last, point) <= f64::EPSILON) { return Ok(DwgOutcome::default()); }
    if tool == "polyline" && !session.points.is_empty() {
        let bulge = if session.arc { tangent_bulge(&session.points, &session.bulges, point).ok_or(DwgEditFault::Degenerate)? } else { 0.0 };
        session.bulges.resize(session.points.len() - 1, 0.0);
        session.bulges.push(bulge);
    }
    session.points.push(point);
    let points = session.points.clone();
    let count = points.len();
    let options = session.options.clone();
    let edit = match tool.as_str() {
        "point" => create_point(drawing, header, space, point)?,
        "insert" => {
            let blocks = panels::blocks(context.snapshot);
            let block = blocks.iter().find(|(handle, ..)| *handle == options.block).or_else(|| blocks.first()).map(|(handle, ..)| *handle).ok_or(DwgEditFault::MissingObject)?;
            create_insert(drawing, header, space, block, point, [options.insert_scale, options.insert_scale], options.insert_rotation.to_radians())?
        }
        "line" if count >= 2 => {
            let edit = create_line(drawing, header, space, points[count - 2], point)?;
            session.points = vec![point];
            return drawn(context, session, edit);
        }
        "rectangle" if count == 2 => create_rectangle(drawing, header, space, points[0], points[1])?,
        "polygon" if count == 2 => create_polygon(drawing, header, space, points[0], distance(points[0], points[1]), options.sides, true, angle_of(points[0], points[1]))?,
        "circle" if count == 2 && options.circle_mode.is_empty() => create_circle(drawing, header, space, points[0], distance(points[0], points[1]))?,
        "circle" if count == 2 && options.circle_mode == "2p" => create_circle(drawing, header, space, [(points[0][0] + points[1][0]) / 2.0, (points[0][1] + points[1][1]) / 2.0], distance(points[0], points[1]) / 2.0)?,
        "circle" if count == 3 && options.circle_mode == "3p" => {
            let (center, radius) = circle_through(points[0], points[1], points[2]).ok_or(DwgEditFault::Degenerate)?;
            create_circle(drawing, header, space, center, radius)?
        }
        "arc" if count == 3 && options.arc_mode == "sce" => create_arc(drawing, header, space, points[1], distance(points[1], points[0]), angle_of(points[1], points[0]), angle_of(points[1], points[2]))?,
        "arc" if count == 3 => create_arc_three_points(drawing, header, space, points[0], points[1], points[2])?,
        "ellipse" if count == if options.ellipse_arc { 5 } else { 3 } => {
            let major = [points[1][0] - points[0][0], points[1][1] - points[0][1]];
            let length = major[0].hypot(major[1]);
            if length == 0.0 { return Err(DwgEditFault::Degenerate.into()); }
            let minor = (major[0] * (points[2][1] - points[0][1]) - major[1] * (points[2][0] - points[0][0])).abs() / length;
            let ratio = (minor / length).min(1.0);
            let parameter = |at: [f64; 2]| {
                let offset = [at[0] - points[0][0], at[1] - points[0][1]];
                ((major[0] * offset[1] - major[1] * offset[0]) / ratio).atan2(major[0] * offset[0] + major[1] * offset[1])
            };
            let (start, end) = if options.ellipse_arc { (parameter(points[3]), parameter(points[4])) } else { (0.0, std::f64::consts::TAU) };
            create_ellipse(drawing, header, space, points[0], major, ratio, start, end)?
        }
        "dimension-linear" if count == 3 => {
            let spread = |axis: usize| (points[2][axis] - (points[0][axis] + points[1][axis]) / 2.0).abs();
            let rotation = if spread(1) >= spread(0) { 0.0 } else { std::f64::consts::FRAC_PI_2 };
            create_linear_dimension(drawing, header, space, points[0], points[1], points[2], rotation)?
        }
        "dimension-aligned" if count == 3 => create_aligned_dimension(drawing, header, space, points[0], points[1], points[2])?,
        "dimension-angular" if count == 4 => create_angular_dimension(drawing, header, space, points[0], points[1], points[2], points[3])?,
        "mtext" if count == 2 => {
            session.open_entry("mtext", String::new());
            return Ok(DwgOutcome::default());
        }
        "move" if count == 2 => move_entities(drawing, header, &unlocked(context, session)?, [points[1][0] - points[0][0], points[1][1] - points[0][1]])?,
        "copy" if count == 2 => {
            let edit = copy_entities(drawing, header, &unlocked(context, session)?, [points[1][0] - points[0][0], points[1][1] - points[0][1]])?;
            session.points.truncate(1);
            return Ok(DwgOutcome { mutations: edit.mutations, ..DwgOutcome::default() });
        }
        "rotate" if count == 2 => rotate_entities(drawing, header, &unlocked(context, session)?, points[0], angle_of(points[0], points[1]))?,
        "scale" if count == 3 => {
            let reference = distance(points[0], points[1]);
            if reference == 0.0 { return Err(DwgEditFault::Degenerate.into()); }
            scale_entities(drawing, header, &unlocked(context, session)?, points[0], distance(points[0], points[2]) / reference)?
        }
        "mirror" if count == 2 => mirror_entities(drawing, header, &unlocked(context, session)?, points[0], points[1], !options.erase_source)?,
        "align" if count == 4 => align_entities(drawing, header, &unlocked(context, session)?, [points[0], points[2]], [points[1], points[3]], false)?,
        "zoom-window" if count == 2 => {
            let (a, b) = (points[0], points[1]);
            let bounds = [a[0].min(b[0]), a[1].min(b[1]), a[0].max(b[0]), a[1].max(b[1])];
            session.frame(canvas::canvas_bounds(context.scene.origin(), bounds));
            session.points.clear();
            return arm("select");
        }
        "measure-distance" => {
            if count >= 2 {
                let (from, to) = (points[count - 2], points[count - 1]);
                let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
                session.measure = "distance".into();
                session.measured = vec![dx.hypot(dy), dx, dy, dy.atan2(dx).to_degrees().rem_euclid(360.0), input::path_length(&points)];
            }
            return Ok(DwgOutcome::default());
        }
        "measure-area" => {
            if count >= 3 {
                let mut closed = points.clone();
                closed.push(points[0]);
                session.measure = "area".into();
                session.measured = vec![input::polygon_area(&points), input::path_length(&closed)];
            }
            return Ok(DwgOutcome::default());
        }
        "measure-angle" => {
            if count == 3 {
                session.measure = "angle".into();
                session.measured = vec![input::angle_between(points[0], points[1], points[2])];
                session.points.clear();
            }
            return Ok(DwgOutcome::default());
        }
        _ => return Ok(DwgOutcome::default()),
    };
    session.points.clear();
    if MODIFY_TOOLS.contains(&tool.as_str()) { return Ok(applied(edit)); }
    drawn(context, session, edit)
}

/// ✅️ Finishes what the armed tool is doing: the object collection of a modify tool, or a tool that takes any number of points.
pub fn finish(context: &DwgToolContext<'_>, session: &mut DwgSession) -> Step {
    let (drawing, header, space) = (&context.snapshot.drawing, &context.snapshot.header, edit_space(session));
    session.close_entry();
    if session.selecting {
        session.selecting = false;
        return Ok(DwgOutcome::default());
    }
    let points = std::mem::take(&mut session.points);
    let bulges = std::mem::take(&mut session.bulges);
    session.picks.clear();
    session.arc = false;
    session.press = None;
    let edit = match session.tool() {
        "polyline" if points.len() >= 2 => create_polyline(drawing, header, space, &vertices(&points, &bulges), false)?,
        "hatch" if points.len() >= 3 => return hatch(context, session, &[vertices(&points, &[])]),
        "hatch" if points.is_empty() && !context.selection.is_empty() => {
            let loops: Vec<_> = closed_outlines(context, context.selection).iter().filter_map(|(_, outline)| outline.boundary()).collect();
            if loops.is_empty() { return Err(DwgEditorFault::Refused("no-boundary")); }
            return hatch(context, session, &loops);
        }
        "leader" if points.len() >= 2 => create_leader(drawing, header, space, &points)?,
        "spline" if points.len() >= 2 => create_spline(drawing, header, space, &points, (points.len() as u32 - 1).min(3), false)?,
        _ => return Ok(DwgOutcome::default()),
    };
    drawn(context, session, edit)
}

/// ⏎️ Enter: finishes what runs, else leaves the armed tool, else arms the last tool again.
pub fn enter(context: &DwgToolContext<'_>, session: &mut DwgSession) -> Step {
    let boundary = session.tool() == "hatch" && context.selection.iter().any(|&handle| !matches!(body_of(context.snapshot, handle), Some(DwgEntityBody::Hatch(_))));
    if !session.points.is_empty() || session.selecting || session.input_open || boundary {
        return finish(context, session);
    }
    if session.tool() != "select" { return arm("select"); }
    match TOOLS.iter().find(|tool| **tool == session.last_tool) {
        Some(tool) => arm(tool),
        None => Ok(DwgOutcome::default()),
    }
}

/// 🖱️ A double click: text is edited where it stands, a tool that takes any number of points finishes.
pub fn double_click(context: &DwgToolContext<'_>, session: &mut DwgSession) -> Step {
    if session.tool() != "select" {
        return if matches!(session.tool(), "polyline" | "spline" | "leader" | "hatch") { finish(context, session) } else { Ok(DwgOutcome::default()) };
    }
    let Some(handle) = session.cursor.and_then(|at| pick_one(context, session, at)).filter(|&handle| !locked(context, handle)) else { return Ok(DwgOutcome::default()) };
    let entry = match body_of(context.snapshot, handle) {
        Some(DwgEntityBody::Text(text)) => Some(("edit", text.value.clone())),
        Some(DwgEntityBody::MText(text)) => Some(("edit", text.value.replace("\\P", "\n"))),
        Some(body) => current::dimension(body).map(|dimension| ("override", dimension.user_text.clone())),
        None => None,
    };
    let Some((prompt, seed)) = entry else { return Ok(DwgOutcome::default()) };
    session.open_entry(prompt, seed);
    session.editing = handle;
    select(DwgMerge::Replace, vec![handle])
}

fn vertices(points: &[[f64; 2]], bulges: &[f64]) -> Vec<DwgEditVertex> {
    points.iter().enumerate().map(|(index, &point)| DwgEditVertex { point, bulge: bulges.get(index).copied().unwrap_or(0.0) }).collect()
}

/// ⎋️ Escape: drops the gesture, or else the selection and the tool.
pub fn escape(session: &mut DwgSession) -> Step {
    let busy = !session.points.is_empty() || session.press.is_some() || session.input_open || session.selecting || !session.measure.is_empty();
    session.cancel();
    if busy { return Ok(DwgOutcome::default()); }
    Ok(DwgOutcome { selection: Some((DwgMerge::Replace, Vec::new())), requests: vec![DwgHostRequest::ArmTool("select")], ..DwgOutcome::default() })
}

/// ⌫️ Takes back the last point of a running tool; erases the selection only when no tool is armed.
pub fn backspace(context: &DwgToolContext<'_>, session: &mut DwgSession) -> Step {
    if session.points.pop().is_some() {
        session.bulges.truncate(session.points.len().saturating_sub(1));
        session.picks.truncate(session.points.len());
        return Ok(DwgOutcome::default());
    }
    if session.tool() == "select" && !context.selection.is_empty() {
        return command(context, session, "erase-selection", &DwgArgs(None));
    }
    Ok(DwgOutcome::default())
}

/// ⌨️ What the entry line submitted: the answer to its question, a command name, a value the tool reads, or a coordinate.
pub fn enter_input(context: &DwgToolContext<'_>, session: &mut DwgSession, text: &str) -> Step {
    let (drawing, header, space) = (&context.snapshot.drawing, &context.snapshot.header, edit_space(session));
    let prompt = session.prompt.clone();
    match prompt.as_str() {
        "height" => {
            if !text.trim().is_empty() {
                session.options.height = text.trim().parse::<f64>().ok().filter(|height| height.is_finite() && *height > 0.0).ok_or(DwgEditorFault::Input)?;
            }
            let seed = session.options.text.clone();
            session.open_entry("text", seed);
            return Ok(DwgOutcome::default());
        }
        "text" | "mtext" => {
            if text.trim().is_empty() { return Err(DwgEditorFault::Refused("empty-text")); }
            let points = std::mem::take(&mut session.points);
            session.close_entry();
            let edit = match (prompt.as_str(), points.as_slice()) {
                ("text", [at]) => {
                    session.options.text = text.into();
                    create_text(drawing, header, space, *at, session.options.height, 0.0, text)?
                }
                ("mtext", [a, b]) => create_mtext(drawing, header, space, [a[0].min(b[0]), a[1].max(b[1])], (b[0] - a[0]).abs(), session.options.height, 0.0, text)?,
                _ => return Ok(DwgOutcome::default()),
            };
            return drawn(context, session, edit);
        }
        "edit" | "override" => {
            let handle = session.editing;
            session.close_entry();
            let edit = if prompt == "override" {
                current::override_dimension(context.snapshot, handle, text)?
            } else {
                if text.trim().is_empty() { return Err(DwgEditorFault::Refused("empty-text")); }
                let value = if matches!(body_of(context.snapshot, handle), Some(DwgEntityBody::MText(_))) { text.replace('\n', "\\P") } else { text.into() };
                set_property(drawing, header, &[handle], DwgEditProperty::Value(value))?
            };
            return Ok(DwgOutcome { mutations: edit.mutations, ..DwgOutcome::default() });
        }
        _ => {}
    }
    let text = text.trim();
    session.close_entry();
    if text.is_empty() { return enter(context, session); }
    let word = text.to_lowercase();
    if session.tool() == "polyline" && !session.points.is_empty() {
        match word.as_str() {
            "c" | "close" | "schliessen" | "schließen" if session.points.len() >= 3 => return close_polyline(context, session),
            "a" | "arc" | "bogen" => { session.arc = true; return Ok(DwgOutcome::default()); }
            "l" | "line" | "linie" => { session.arc = false; return Ok(DwgOutcome::default()); }
            _ => {}
        }
    }
    let tool = session.tool().to_string();
    match (tool.as_str(), word.as_str()) {
        (_, "u" | "undo" | "zurück") => { if session.points.pop().is_some() { session.bulges.truncate(session.points.len().saturating_sub(1)); } return Ok(DwgOutcome::default()); }
        ("hatch", "s" | "solid" | "voll") => { session.options.hatch_patterned = false; return Ok(DwgOutcome::default()); }
        ("hatch", "p" | "pattern" | "muster") => { session.options.hatch_patterned = true; return Ok(DwgOutcome::default()); }
        ("mirror", "d" | "delete" | "löschen") => { session.options.erase_source = true; return Ok(DwgOutcome::default()); }
        ("mirror", "k" | "keep" | "behalten") if !session.points.is_empty() => { session.options.erase_source = false; return Ok(DwgOutcome::default()); }
        _ => {}
    }
    if let Some(outcome) = typed_value(context, session, &word)? { return Ok(outcome); }
    let mut words = word.split_whitespace();
    if let Some(typed) = words.next().and_then(command_line::parse) {
        return run_typed(context, session, typed, &words.collect::<Vec<_>>());
    }
    let point = input::parse_point(text, session.points.last().copied(), session.cursor).ok_or(DwgEditorFault::Input)?;
    session.cursor = Some(point);
    commit_point(context, session, point)
}

fn close_polyline(context: &DwgToolContext<'_>, session: &mut DwgSession) -> Step {
    let points = std::mem::take(&mut session.points);
    let mut bulges = std::mem::take(&mut session.bulges);
    if session.arc {
        bulges.resize(points.len() - 1, 0.0);
        bulges.push(tangent_bulge(&points, &bulges, points[0]).ok_or(DwgEditFault::Degenerate)?);
    }
    session.arc = false;
    let edit = create_polyline(&context.snapshot.drawing, &context.snapshot.header, edit_space(session), &vertices(&points, &bulges), true)?;
    drawn(context, session, edit)
}

/// 🔢️ A number the armed tool reads as a distance, radius, count, angle or factor; `None` when it is something else.
fn typed_value(context: &DwgToolContext<'_>, session: &mut DwgSession, word: &str) -> Result<Option<DwgOutcome>, DwgEditorFault> {
    let (drawing, header, space) = (&context.snapshot.drawing, &context.snapshot.header, edit_space(session));
    if session.tool() == "chamfer" {
        let distances: Vec<f64> = word.split([',', ' ']).filter(|part| !part.is_empty()).filter_map(|part| part.parse().ok()).filter(|value: &f64| value.is_finite() && *value >= 0.0).collect();
        return Ok(match distances.as_slice() {
            [first] => { (session.options.distance, session.options.distance2) = (*first, 0.0); Some(DwgOutcome::default()) }
            [first, second] => { (session.options.distance, session.options.distance2) = (*first, *second); Some(DwgOutcome::default()) }
            _ => None,
        });
    }
    let Ok(value) = word.parse::<f64>() else { return Ok(None) };
    if !value.is_finite() { return Err(DwgEditorFault::Input); }
    let kept = Ok(Some(DwgOutcome::default()));
    let first = session.points.first().copied();
    let tool = session.tool().to_string();
    let outcome = match (tool.as_str(), session.points.len()) {
        ("offset", _) => { session.options.distance = value.abs(); return kept; }
        ("fillet", _) => { session.options.radius = value.max(0.0); return kept; }
        ("polygon", 0) => { session.options.sides = value.clamp(3.0, 1024.0) as u32; return kept; }
        ("circle", _) if session.options.circle_mode == "ttr" => { session.options.circle_radius = value.abs(); return kept; }
        ("circle", 1) if session.options.circle_mode.is_empty() => drawn(context, session, create_circle(drawing, header, space, first.unwrap_or_default(), value)?)?,
        ("polygon", 1) => drawn(context, session, create_polygon(drawing, header, space, first.unwrap_or_default(), value, session.options.sides, true, 0.0)?)?,
        ("rotate", 1) => applied(rotate_entities(drawing, header, &unlocked(context, session)?, first.unwrap_or_default(), value.to_radians())?),
        ("scale", 1 | 2) => applied(scale_entities(drawing, header, &unlocked(context, session)?, first.unwrap_or_default(), value)?),
        ("ellipse", 2) if value > 0.0 => {
            let (center, end) = (session.points[0], session.points[1]);
            let major = [end[0] - center[0], end[1] - center[1]];
            let length = major[0].hypot(major[1]).max(1e-12);
            let ratio = if value <= 1.0 { value } else { (value / length).min(1.0) };
            let at = [center[0] - major[1] * ratio, center[1] + major[0] * ratio];
            return commit_point(context, session, at).map(Some);
        }
        _ => return Ok(None),
    };
    session.points.clear();
    Ok(Some(outcome))
}

fn run_typed(context: &DwgToolContext<'_>, session: &mut DwgSession, typed: DwgTyped, rest: &[&str]) -> Step {
    let number = |at: usize| rest.get(at).and_then(|word| word.parse::<f64>().ok()).filter(|value| value.is_finite());
    match typed {
        DwgTyped::Tool(tool) => {
            match (tool, rest.first().copied()) {
                ("circle", Some(mode)) => session.options.circle_mode = match mode { "2p" | "3p" | "ttr" => mode.into(), _ => String::new() },
                ("arc", Some(mode)) => session.options.arc_mode = if mode == "sce" { mode.into() } else { String::new() },
                ("ellipse", Some(mode)) => session.options.ellipse_arc = matches!(mode, "a" | "arc" | "bogen"),
                _ => {}
            }
            arm(tool)
        }
        DwgTyped::Command("array-rectangular") => {
            if let (Some(rows), Some(columns)) = (number(0), number(1)) { (session.options.rows, session.options.columns) = (rows as u32, columns as u32); }
            if let (Some(row), Some(column)) = (number(2), number(3)) { (session.options.row_spacing, session.options.column_spacing) = (row, column); }
            command(context, session, "array-rectangular", &DwgArgs(None))
        }
        DwgTyped::Command("array-polar") => {
            if let Some(count) = number(0) { session.options.count = count as u32; }
            if let Some(angle) = number(1) { session.options.angle = angle; }
            command(context, session, "array-polar", &DwgArgs(None))
        }
        DwgTyped::Command(action) => command(context, session, action, &DwgArgs(None)),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
