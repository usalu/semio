//! 🪃️ Fillet two straight walls or two straight beams: press the first on the side that stays, then the second one the same way. Both are trimmed or extended to the points where
//! a circle of the chosen radius touches them, and an arc wall (or arc beam) of the type of the first one joins those points, all in one history row. The radius is the typed
//! number, else the tool option, else half a metre. Refused: parallel or curved members, a wall with a beam, a radius that does not fit the kept parts and a hosted opening that
//! would no longer fit its wall. Escape drops the first pick.

use semio_s_artifact_bim_model_coordination::editor::bim::gestures::transform::outline;
use semio_s_artifact_bim_model_coordination::editor::bim::gestures::typed;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::{Pointer, Step, Tool, ToolContext, ToolEvent, PICK_PIXELS, REJECTED};
use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::diff::algebra::Assigned;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::mutations::placement::width_of;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Axis;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{Beam, ModelSnapshot, Wall};
use semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::{axis_of, dist, flatten, from_point2, project, P};
use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::{Mark, Preview, Style};

/// 🚫️ The two members never meet: they are parallel.
pub const PARALLEL: &str = "bim.fillet.parallel";
/// 🚫️ Only straight members can be rounded.
pub const CURVED: &str = "bim.fillet.curved";
/// 🚫️ The radius does not fit between the members.
pub const TOO_WIDE: &str = "bim.fillet.radius";
/// 🚫️ A wall and a beam cannot be rounded into one another.
pub const MIXED: &str = "bim.fillet.mixed";
/// 🚫️ A hosted opening would no longer fit its shortened wall.
pub const OPENING: &str = "bim.fillet.opening";
/// 📏️ The radius used until one is typed or chosen, in metres.
pub const DEFAULT_RADIUS: f64 = 0.5;
/// 📏️ The shortest part of a member the fillet leaves, in metres.
const MIN_KEPT: f64 = 1e-3;
/// 📏️ The flattening tolerance of a previewed arc, in metres.
const FLATTEN_TOLERANCE: f64 = 0.005;
/// 📏️ Two points closer than this are unmoved, in metres.
const UNMOVED: f64 = 1e-9;

/// 🪃️ One member after the fillet: its new ends and whether its start is the one that moved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kept {
    pub start: P,
    pub end: P,
    pub start_moved: bool,
}

/// 🪃️ The fillet of two straight members: both after the trim and the arc between them, oriented to carry on the first one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rounded {
    pub first: Kept,
    pub second: Kept,
    pub arc: (P, P, f64),
}

/// 🚫️ Why two axes cannot be rounded; a radius that is too wide carries the largest one that fits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Flaw {
    Parallel,
    Curved,
    TooWide(f64),
}

fn minus(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}

fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

fn cross(a: P, b: P) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

fn along(origin: P, direction: P, distance: f64) -> P {
    [origin[0] + direction[0] * distance, origin[1] + direction[1] * distance]
}

fn clean(p: P) -> P {
    p.map(|value| (value * 1e9).round() / 1e9 + 0.0)
}

fn line_of(axis: &Axis) -> Result<(P, P), Flaw> {
    match axis {
        Axis::Line { start, end } => Ok((from_point2(*start), from_point2(*end))),
        Axis::Arc { .. } => Err(Flaw::Curved),
    }
}

/// 🧭️ The unit direction from the corner to the kept part of a member, the far end of that part and how far it lies.
fn kept_part((start, end): (P, P), corner: P, press: P) -> (P, P, bool, f64) {
    let length = dist(start, end);
    let unit = [(end[0] - start[0]) / length, (end[1] - start[1]) / length];
    let pressed = dot(minus(press, corner), unit);
    let side = if pressed.abs() > MIN_KEPT { pressed.signum() } else { (dot(minus(start, corner), unit) + dot(minus(end, corner), unit)).signum() };
    let out = [unit[0] * side, unit[1] * side];
    let far_is_end = dot(minus(end, corner), out) >= dot(minus(start, corner), out);
    let far = if far_is_end { end } else { start };
    (out, far, far_is_end, dot(minus(far, corner), out))
}

/// 🪃️ The fillet of radius `radius` between two straight axes, each pressed on the side that stays.
pub fn round(first: &Axis, first_press: P, second: &Axis, second_press: P, radius: f64) -> Result<Rounded, Flaw> {
    let (a, b) = (line_of(first)?, line_of(second)?);
    let (d, e) = (minus(a.1, a.0), minus(b.1, b.0));
    let turn = cross(d, e);
    if turn.abs() <= 1e-9 * dist(a.0, a.1) * dist(b.0, b.1) {
        return Err(Flaw::Parallel);
    }
    let corner = along(a.0, d, cross(minus(b.0, a.0), e) / turn);
    let (u, far_a, end_a, reach_a) = kept_part(a, corner, first_press);
    let (v, far_b, end_b, reach_b) = kept_part(b, corner, second_press);
    let half = dot(u, v).clamp(-1.0, 1.0).acos() / 2.0;
    let tangent = radius / half.tan();
    let room = reach_a.min(reach_b) - MIN_KEPT;
    if !(radius > 0.0 && tangent <= room) {
        return Err(Flaw::TooWide((room * half.tan()).max(0.0)));
    }
    let (touch_a, touch_b) = (clean(along(corner, u, tangent)), clean(along(corner, v, tangent)));
    let kept = |far: P, far_is_end: bool, touch: P| if far_is_end { Kept { start: touch, end: far, start_moved: true } } else { Kept { start: far, end: touch, start_moved: false } };
    let bulge = cross([-u[0], -u[1]], v).signum() * ((std::f64::consts::PI - 2.0 * half) / 4.0).tan();
    let arc = if end_a { (touch_b, touch_a, -bulge) } else { (touch_a, touch_b, bulge) };
    Ok(Rounded { first: kept(far_a, end_a, touch_a), second: kept(far_b, end_b, touch_b), arc })
}

/// 🏚️ The mutations that give `wall` its kept axis, its openings keeping their place in the world; the order lets the edit and its undo both fit.
fn reshaped_wall(snapshot: &ModelSnapshot, id: &str, wall: &Wall, kept: Kept) -> Result<Vec<ModelMutation>, &'static str> {
    let (start, end) = line_of(&wall.axis).map_err(|_| CURVED)?;
    if dist(start, kept.start) <= UNMOVED && dist(end, kept.end) <= UNMOVED {
        return Ok(Vec::new());
    }
    let length = dist(kept.start, kept.end);
    let shift = if kept.start_moved { dot(minus(kept.start, start), minus(end, start)) / dist(start, end) } else { 0.0 };
    let mut hosted: Vec<_> = snapshot.openings.iter().filter(|(_, opening)| opening.host == id).collect();
    hosted.sort_by(|a, b| a.1.offset.total_cmp(&b.1.offset));
    if shift < 0.0 {
        hosted.reverse();
    }
    let mut moves = Vec::new();
    for (opening_id, opening) in hosted {
        let offset = ((opening.offset - shift) * 1e9).round() / 1e9;
        let half = width_of(snapshot, opening).unwrap_or(0.0) / 2.0;
        if offset < half - UNMOVED || offset > length - half + UNMOVED {
            return Err(OPENING);
        }
        if offset != opening.offset {
            moves.push(ModelMutation::MoveOpening(semio_s_artifact_bim_model_mut_any_79::standards::v1::subsets::any::schema::mutations::move_opening::MoveOpening { id: opening_id.clone(), offset, host: None }));
        }
    }
    let axis = ModelMutation::SetWallAxis(semio_s_artifact_bim_model_mut_any_161::standards::v1::subsets::any::schema::mutations::set_wall_axis::SetWallAxis { id: id.to_string(), axis: axis_of(kept.start, kept.end, 0.0) });
    if shift > 0.0 {
        moves.push(axis);
    } else {
        moves.insert(0, axis);
    }
    Ok(moves)
}

/// 🪵️ The top offset of a beam at a distance along its axis from its start, the incline carried on past the ends.
fn top_at(beam: &Beam, at: P) -> f64 {
    let Ok((start, end)) = line_of(&beam.axis) else { return beam.top_offset };
    let length = dist(start, end);
    let fraction = dot(minus(at, start), minus(end, start)) / (length * length);
    ((beam.top_offset + (beam.end_top_offset.unwrap_or(beam.top_offset) - beam.top_offset) * fraction) * 1e9).round() / 1e9 + 0.0
}

/// 🪵️ The mutations that give `beam` its kept axis and, for an inclined one, the heights of its new ends.
fn reshaped_beam(id: &str, beam: &Beam, kept: Kept) -> Result<Vec<ModelMutation>, &'static str> {
    let (start, end) = line_of(&beam.axis).map_err(|_| CURVED)?;
    if dist(start, kept.start) <= UNMOVED && dist(end, kept.end) <= UNMOVED {
        return Ok(Vec::new());
    }
    let mut mutations = vec![ModelMutation::SetBeamAxis(semio_s_artifact_bim_model_mut_any_163::standards::v1::subsets::any::schema::mutations::set_beam_axis::SetBeamAxis { id: id.to_string(), axis: axis_of(kept.start, kept.end, 0.0) })];
    if beam.end_top_offset.is_some() {
        mutations.push(ModelMutation::SetBeam(semio_s_artifact_bim_model_mut_any_170::standards::v1::subsets::any::schema::mutations::set_beam::SetBeam { id: id.to_string(), beam_type: None, top_offset: Some(top_at(beam, kept.start)), end_top_offset: Some(Assigned::new(Some(top_at(beam, kept.end)))), name: None }));
    }
    Ok(mutations)
}

/// 🪃️ The history row that rounds the two walls or beams pressed at the two points, the arc member named `new_id` and `name`; the radius that fits comes with a refusal for width.
pub fn filleted(snapshot: &ModelSnapshot, first: (&str, P), second: (&str, P), radius: f64, new_id: &str, name: &str) -> Result<Vec<ModelMutation>, (&'static str, Option<f64>)> {
    let refused = |flaw: Flaw| match flaw {
        Flaw::Parallel => (PARALLEL, None),
        Flaw::Curved => (CURVED, None),
        Flaw::TooWide(largest) => (TOO_WIDE, Some(largest)),
    };
    let plain = |code: &'static str| (code, None);
    if let (Some(a), Some(b)) = (snapshot.walls.get(first.0), snapshot.walls.get(second.0)) {
        let rounded = round(&a.axis, first.1, &b.axis, second.1, radius).map_err(refused)?;
        let mut mutations = reshaped_wall(snapshot, first.0, a, rounded.first).map_err(plain)?;
        mutations.extend(reshaped_wall(snapshot, second.0, b, rounded.second).map_err(plain)?);
        let (start, end, bulge) = rounded.arc;
        let wall = Wall { axis: axis_of(start, end, bulge), name: name.to_string(), start_join: None, end_join: None, ..a.clone() };
        mutations.push(ModelMutation::CreateWall(semio_s_artifact_bim_model_mut_any_173::standards::v1::subsets::any::schema::mutations::create_wall::CreateWall { id: new_id.to_string(), wall }));
        return Ok(mutations);
    }
    let (Some(a), Some(b)) = (snapshot.beams.get(first.0), snapshot.beams.get(second.0)) else { return Err(plain(MIXED)) };
    let rounded = round(&a.axis, first.1, &b.axis, second.1, radius).map_err(refused)?;
    let mut mutations = reshaped_beam(first.0, a, rounded.first).map_err(plain)?;
    mutations.extend(reshaped_beam(second.0, b, rounded.second).map_err(plain)?);
    let (start, end, bulge) = rounded.arc;
    let (from, to) = if rounded.first.start_moved { (top_at(b, start), top_at(a, end)) } else { (top_at(a, start), top_at(b, end)) };
    let beam = Beam { axis: axis_of(start, end, bulge), top_offset: from, end_top_offset: (to != from).then_some(to), name: name.to_string(), ..a.clone() };
    mutations.push(ModelMutation::CreateBeam(semio_s_artifact_bim_model_mut_any_160::standards::v1::subsets::any::schema::mutations::create_beam::CreateBeam { id: new_id.to_string(), beam }));
    Ok(mutations)
}

/// 🪃️ The first member with the point it was pressed at, the pointer and the radius typed during this gesture.
#[derive(Default)]
pub struct Fillet {
    held: Option<(String, P)>,
    pointer: Option<Pointer>,
    radius: Option<f64>,
}

fn member_at(ctx: &ToolContext<'_>, pointer: &Pointer) -> Option<String> {
    let reach = pointer.tolerance * PICK_PIXELS;
    let storey = ctx.storey()?;
    let shown = ctx.shown();
    ctx.pick_element(pointer.at, reach)
        .filter(|id| ctx.snapshot.walls.contains_key(id) || ctx.snapshot.beams.contains_key(id))
        .or_else(|| ctx.snapshot.beams.iter().filter(|(id, beam)| beam.storey == storey && shown.element(id)).map(|(id, beam)| (project(&beam.axis, pointer.at).distance, id)).filter(|(distance, _)| *distance <= reach).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, id)| id.clone()))
}

fn drawn(mutations: &[ModelMutation]) -> Vec<Mark> {
    let path = |axis: &Axis, style: Style| {
        let (Axis::Line { start, end } | Axis::Arc { start, end, .. }) = axis;
        let bulge = if let Axis::Arc { bulge, .. } = axis { *bulge } else { 0.0 };
        Mark::path(&flatten(from_point2(*start), from_point2(*end), bulge, FLATTEN_TOLERANCE), false, style)
    };
    mutations
        .iter()
        .filter_map(|mutation| match mutation {
            ModelMutation::SetWallAxis(set) => Some(path(&set.axis, Style::Ghost)),
            ModelMutation::SetBeamAxis(set) => Some(path(&set.axis, Style::Ghost)),
            ModelMutation::CreateWall(create) => Some(path(&create.wall.axis, Style::Ghost)),
            ModelMutation::CreateBeam(create) => Some(path(&create.beam.axis, Style::Ghost)),
            _ => None,
        })
        .collect()
}

impl Fillet {
    fn radius(&self, ctx: &ToolContext<'_>) -> f64 {
        self.radius.or_else(|| ctx.option("fillet.radius").and_then(|value| value.parse().ok()).filter(|radius: &f64| *radius > 0.0)).unwrap_or(DEFAULT_RADIUS)
    }

    fn name(ctx: &ToolContext<'_>, wall: bool) -> String {
        let storey = ctx.storey();
        if wall {
            ctx.name_of(|labels| labels.kind_wall, ctx.snapshot.walls.values().filter(|row| Some(row.storey.as_str()) == storey).count())
        } else {
            ctx.name_of(|labels| labels.kind_beam, ctx.snapshot.beams.values().filter(|row| Some(row.storey.as_str()) == storey).count())
        }
    }

    fn apply(&mut self, ctx: &mut ToolContext<'_>, second: &str, at: P) -> Step {
        let Some((first, pressed)) = self.held.clone() else { return Step::default() };
        let wall = ctx.snapshot.walls.contains_key(&first);
        let (new_id, name) = (ctx.mint(if wall { "wall" } else { "beam" }), Self::name(ctx, wall));
        match filleted(ctx.snapshot, (&first, pressed), (second, at), self.radius(ctx), &new_id, &name) {
            Ok(mutations) => {
                let fits = mutations.iter().all(|mutation| !matches!(mutation, ModelMutation::CreateWall(_) | ModelMutation::CreateBeam(_)) || ctx.accepts(mutation));
                if !fits {
                    return Step::refuse(REJECTED);
                }
                self.held = None;
                Step::mutate(mutations)
            }
            Err((code, largest)) => Step { params: largest.map(|largest| vec![("max", format!("{largest:.2}"))]).unwrap_or_default(), ..Step::refuse(code) },
        }
    }
}

impl Tool for Fillet {
    fn busy(&self) -> bool {
        self.held.is_some()
    }

    fn line(&mut self, _ctx: &mut ToolContext<'_>, line: &str) -> Option<Step> {
        let radius = typed::number(line)?;
        if radius <= 0.0 {
            return Some(Step::refuse(typed::INVALID));
        }
        self.radius = Some(radius);
        Some(Step::default())
    }

    fn event(&mut self, ctx: &mut ToolContext<'_>, event: &ToolEvent) -> Step {
        match event {
            ToolEvent::Down(pointer) => {
                self.pointer = Some(*pointer);
                let Some(member) = member_at(ctx, pointer) else { return Step::default() };
                if self.held.as_ref().is_none_or(|(first, _)| *first == member) {
                    self.held = Some((member, pointer.at));
                    return Step::default();
                }
                self.apply(ctx, &member, pointer.at)
            }
            ToolEvent::Move(pointer) => {
                self.pointer = Some(*pointer);
                Step::default()
            }
            ToolEvent::Escape | ToolEvent::Lost => {
                self.held = None;
                Step::default()
            }
            ToolEvent::Up(_) | ToolEvent::Double(_) | ToolEvent::Finish => Step::default(),
        }
    }

    fn preview(&self, ctx: &ToolContext<'_>) -> Preview {
        let hover = self.pointer.and_then(|pointer| member_at(ctx, &pointer).map(|member| (member, pointer.at)));
        let Some((first, pressed)) = &self.held else { return Preview::of(hover.map_or_else(Vec::new, |(member, _)| outline(ctx, &[member]))) };
        let mut marks = outline(ctx, std::slice::from_ref(first));
        if let Some((second, there)) = hover.filter(|(second, _)| second != first) {
            let radius = self.radius(ctx);
            match filleted(ctx.snapshot, (first, *pressed), (&second, there), radius, "probe", "") {
                Ok(mutations) => {
                    marks.extend(drawn(&mutations));
                    marks.push(Mark::label(there, format!("R {radius:.2} m")));
                }
                Err((_, largest)) => {
                    marks.extend(outline(ctx, &[second]).into_iter().map(|mark| Mark { style: Style::Warning, ..mark }));
                    marks.push(Mark::label(there, largest.map_or_else(|| format!("R {radius:.2} m"), |largest| format!("R {radius:.2} m > {largest:.2} m"))));
                }
            }
        }
        Preview::of(marks)
    }
}
