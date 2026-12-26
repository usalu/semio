//! 🖱️ The pointer gestures of the 3D model window as a pure state machine over the framework's engagement pointer:
//! press, move and release on the working plane, plus commit and cancel from the keyboard. The state is the window's
//! ephemeral transient; only a finished gesture answers a new [`Building`].

use super::building::{upright, Building, Refusal};
use super::geometry::{self, Frame, Rect, P2, P3, COINCIDENCE_M, PLANARITY_M};
use super::plan::{self, Targets};
use crate::transient::EnergyModelWindowTransient as State;
use semio_ui_locale::Locale;

/// 🧰️ The utility that moves what is selected; the default.
pub const SELECT_UTILITY: &str = "select";
/// 🏠️ The utility that draws a zone.
pub const DRAW_ZONE_UTILITY: &str = "draw-zone";
/// 🪟️ The utility that draws a window on the selected wall.
pub const DRAW_WINDOW_UTILITY: &str = "draw-window";
/// 📏️ Storey height of a drawn zone until another is typed.
pub const DEFAULT_HEIGHT_M: f64 = 3.0;
/// 🌐️ Grid of drawn footprints and moves.
pub const GRID_M: f64 = 0.1;
/// 🔳️ Grid of drawn windows.
pub const WINDOW_GRID_M: f64 = 0.05;
/// 👌️ Pointer reach in screen pixels.
pub const REACH_PX: f64 = 10.0;

/// 🧰️ The gesture tool of a utility id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Select,
    DrawZone,
    DrawWindow,
}

impl Tool {
    /// 🧭️ The tool of the armed utility.
    pub fn of(utility: Option<&str>) -> Self {
        match utility { Some(DRAW_ZONE_UTILITY) => Self::DrawZone, Some(DRAW_WINDOW_UTILITY) => Self::DrawWindow, _ => Self::Select }
    }
    /// 🆔️ The utility id.
    pub fn id(self) -> &'static str {
        match self { Self::Select => SELECT_UTILITY, Self::DrawZone => DRAW_ZONE_UTILITY, Self::DrawWindow => DRAW_WINDOW_UTILITY }
    }
}

/// 👆️ One pointer sample on the working plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pointer {
    pub at: P3,
    pub units_per_pixel: f64,
    pub free: bool,
}

impl Pointer {
    fn reach(&self) -> f64 {
        let reach = self.units_per_pixel * REACH_PX;
        if reach.is_finite() && reach > 0.0 { reach.clamp(0.01, 2.0) } else { 0.1 }
    }
}

/// 🚦️ Which pointer event arrived.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Down,
    Move,
    Up,
}

/// 📤️ The next transient state and, when the gesture finished, the next building.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub state: State,
    pub commit: Option<Building>,
}

/// 🧽️ The state of a window with no gesture open; the typed height and level stay.
pub fn idle(state: &State, tool: Tool) -> State {
    State { tool: tool.id().to_string(), height: state.height, base: state.base, period: state.period, ..State::default() }
}

/// 🔏️ Names the geometry a gesture started on, never zero. 🔗️ http://www.isthe.com/chongo/tech/comp/fnv/
fn stamp(building: &Building) -> u32 {
    let zones = building.zones.iter().map(|zone| u64::from(zone.id));
    let faces = building.faces.iter().map(|face| (face.id, &face.ring)).chain(building.apertures.iter().map(|window| (window.id, &window.ring)));
    let words = zones.chain(faces.flat_map(|(id, ring)| std::iter::once(u64::from(id)).chain(ring.iter().flatten().map(|value| value.to_bits()))));
    let hash = words.fold(0xcbf2_9ce4_8422_2325_u64, |hash, word| (hash ^ word).wrapping_mul(0x0100_0000_01b3));
    ((hash >> 32) as u32 ^ hash as u32).max(1)
}

/// ✊️ The gesture of `state` while its tool is armed and its building stands unchanged: a pointer event answered beside the edit that finished it must not bring it back.
fn held_state(state: &State, building: &Building, tool: Tool) -> State {
    if state.tool == tool.id() && (state.stamp == 0 || state.stamp == stamp(building)) { state.clone() } else { idle(state, tool) }
}

fn stamped(mut step: Step, building: &Building) -> Step {
    step.state.stamp = if step.state.held || !step.state.points.is_empty() { stamp(building) } else { 0 };
    step
}

/// 📐️ The storey height a drawn zone gets.
pub fn height_of(state: &State) -> f64 { if state.height > 0.0 { state.height } else { DEFAULT_HEIGHT_M } }

fn points(state: &State) -> Vec<P3> { state.points.chunks_exact(3).map(|chunk| [chunk[0], chunk[1], chunk[2]]).collect() }
fn cursor(state: &State) -> Option<P3> { (state.cursor.len() == 3).then(|| [state.cursor[0], state.cursor[1], state.cursor[2]]) }
fn flat_points(points: &[P3]) -> Vec<f64> { points.iter().flatten().copied().collect() }

fn finished(state: &State, tool: Tool, outcome: Result<Building, Refusal>) -> Step {
    let mut next = idle(state, tool);
    match outcome {
        Ok(building) => Step { state: next, commit: Some(building) },
        Err(refusal) => {
            next.problem = refusal.code().to_string();
            Step { state: next, commit: None }
        }
    }
}

fn round(value: f64, grid: f64) -> f64 { (value / grid).round() * grid }

/// 🧲️ Snaps a footprint point: a zone corner on the level, then a zone edge, then the previous point's axes, then the grid.
pub fn snap_footprint(building: &Building, at: P2, base: f64, previous: Option<P2>, reach: f64) -> P2 {
    let rings = building.snappable().map(|face| &face.ring);
    let corners = rings.clone().flatten().filter(|point| (point[2] - base).abs() < COINCIDENCE_M).map(|point| [point[0], point[1]]);
    if let Some(corner) = corners.map(|corner| (geometry::apart(at, corner), corner)).filter(|(distance, _)| *distance <= reach).min_by(|a, b| a.0.total_cmp(&b.0)) { return corner.1; }
    let edges = rings.flat_map(|ring| (0..ring.len()).map(move |index| (ring[index], ring[(index + 1) % ring.len()]))).filter(|(a, b)| (a[2] - base).abs() < COINCIDENCE_M && (b[2] - base).abs() < COINCIDENCE_M);
    if let Some(near) = edges.map(|(a, b)| geometry::nearest_on_segment(at, [a[0], a[1]], [b[0], b[1]])).map(|near| (geometry::apart(at, near), near)).filter(|(distance, _)| *distance <= reach).min_by(|a, b| a.0.total_cmp(&b.0)) { return near.1; }
    let mut snapped = [round(at[0], GRID_M), round(at[1], GRID_M)];
    if let Some(previous) = previous {
        for axis in 0..2 {
            if (at[axis] - previous[axis]).abs() <= reach { snapped[axis] = previous[axis]; }
        }
    }
    snapped
}

fn snap_window(building: &Building, wall: u32, at: P3, reach: f64) -> P3 {
    let Ok((frame, _, bounds)) = plan::wall_frame(building, wall) else { return at };
    let flat = frame.flat(at);
    let mut lines = [vec![bounds.min[0], bounds.max[0]], vec![bounds.min[1], bounds.max[1]]];
    for window in building.apertures_of(wall) {
        let rect = Rect::around(&frame.flatten(&window.ring));
        lines[0].extend([rect.min[0], rect.max[0]]);
        lines[1].extend([rect.min[1], rect.max[1]]);
    }
    let snapped: P2 = std::array::from_fn(|axis| {
        lines[axis].iter().copied().filter(|line| (line - flat[axis]).abs() <= reach).min_by(|a, b| (a - flat[axis]).abs().total_cmp(&(b - flat[axis]).abs())).unwrap_or_else(|| bounds.min[axis] + round(flat[axis] - bounds.min[axis], WINDOW_GRID_M))
    });
    frame.lift(snapped)
}

fn snap_delta(building: &Building, targets: &Targets, references: &[P3], delta: P3, reach: f64) -> P3 {
    let moved_zones: Vec<u32> = targets.zones.iter().copied().chain(targets.faces.iter().filter_map(|id| building.face(*id).map(|face| face.zone))).collect();
    let others: Vec<P3> = building.snappable().filter(|face| !moved_zones.contains(&face.zone)).flat_map(|face| face.ring.iter().copied()).collect();
    let best = references
        .iter()
        .flat_map(|reference| { let landed = geometry::add(*reference, delta); others.iter().filter(move |other| (other[2] - landed[2]).abs() < COINCIDENCE_M).map(move |other| geometry::sub(*other, landed)) })
        .filter(|correction| geometry::length(*correction) <= reach)
        .min_by(|a, b| geometry::length(*a).total_cmp(&geometry::length(*b)));
    match best { Some(correction) => geometry::add(delta, correction), None => [round(delta[0], GRID_M), round(delta[1], GRID_M), round(delta[2], GRID_M)] }
}

fn upright_selection(building: &Building, selection: &[u32]) -> Option<u32> {
    selection.iter().copied().find(|id| building.face(*id).is_some_and(|face| upright(&face.ring)))
}

fn references(building: &Building, targets: &Targets) -> Vec<P3> {
    let faces = building.faces.iter().filter(|face| targets.faces.contains(&face.id) || targets.zones.contains(&face.zone));
    faces.flat_map(|face| face.ring.iter().copied()).collect()
}

/// ✋️ What the open move or corner drag of `state` would make of the building at `to`.
fn dragged(state: &State, building: &Building, selection: &[u32], to: P3, reach: f64, free: bool, locale: Locale) -> Option<Result<Building, Refusal>> {
    let from = *points(state).first()?;
    let targets = Targets::of(building, selection.iter().copied());
    match state.grab.as_str() {
        "move" => {
            let raw = geometry::sub(to, from);
            let delta = if free { raw } else { snap_delta(building, &targets, &references(building, &targets), raw, reach) };
            Some(plan::move_by(building, &targets, delta))
        }
        "corner" => {
            let held = plan::corners(building, &targets).into_iter().find(|(element, corner, _)| *element == state.target && *corner == state.corner as usize)?.2;
            let raw = geometry::sub(to, from);
            let delta = if free {
                raw
            } else if building.aperture(state.target).is_some() {
                let host = building.aperture(state.target)?.surface;
                geometry::sub(snap_window(building, host, geometry::add(held, raw), reach), held)
            } else {
                let landed = geometry::add(held, raw);
                let snapped = snap_footprint(building, [landed[0], landed[1]], held[2], None, reach);
                [snapped[0] - held[0], snapped[1] - held[1], 0.0]
            };
            Some(plan::move_corner(building, state.target, state.corner as usize, delta))
        }
        "window" => Some(plan::window_between(building, state.target, from, to, locale)),
        _ => None,
    }
}

fn footprint(points: &[P3]) -> Vec<P2> { points.iter().map(|point| [point[0], point[1]]).collect() }

fn rectangle_corners(a: P3, b: P3) -> Vec<P2> { Rect::spanning([a[0], a[1]], [b[0], b[1]]).ring() }

/// ⏩️ Advances the gesture by one pointer event.
pub fn advance(state: &State, building: &Building, tool: Tool, selection: &[u32], phase: Phase, pointer: Pointer, locale: Locale) -> Step {
    stamped(advanced(state, building, tool, selection, phase, pointer, locale), building)
}

fn advanced(state: &State, building: &Building, tool: Tool, selection: &[u32], phase: Phase, pointer: Pointer, locale: Locale) -> Step {
    let mut next = held_state(state, building, tool);
    let reach = pointer.reach();
    let stay = |state: State| Step { state, commit: None };
    if !geometry::finite(&[pointer.at]) { return stay(next); }
    match tool {
        Tool::DrawZone => {
            let placed = points(&next);
            let previous = placed.last().map(|point| [point[0], point[1]]);
            let snapped = if pointer.free { [pointer.at[0], pointer.at[1]] } else { snap_footprint(building, [pointer.at[0], pointer.at[1]], next.base, previous, reach) };
            let at = [snapped[0], snapped[1], next.base];
            next.cursor = at.to_vec();
            match phase {
                Phase::Down => {
                    next.problem.clear();
                    next.held = true;
                    let closes = placed.len() >= 3 && (geometry::distance(at, placed[0]) <= reach || previous.is_some_and(|last| geometry::apart(last, snapped) <= COINCIDENCE_M));
                    if closes { return commit(&next, building, locale); }
                    if placed.last().is_none_or(|last| geometry::distance(*last, at) > COINCIDENCE_M) { next.points.extend(at); }
                    stay(next)
                }
                Phase::Move => stay(next),
                Phase::Up => {
                    let swept = std::mem::take(&mut next.held) && placed.len() == 1 && geometry::distance(placed[0], at) > reach;
                    if swept { return finished(&next, tool, plan::draw_zone(building, &rectangle_corners(placed[0], at), next.base, height_of(&next), None, locale)); }
                    stay(next)
                }
            }
        }
        Tool::DrawWindow => {
            let Some(wall) = upright_selection(building, selection) else { return stay(next) };
            let at = if pointer.free { pointer.at } else { snap_window(building, wall, pointer.at, reach) };
            next.cursor = at.to_vec();
            match phase {
                Phase::Down => {
                    next.problem.clear();
                    (next.held, next.grab, next.target) = (true, "window".to_string(), wall);
                    next.points = at.to_vec();
                    stay(next)
                }
                Phase::Move => stay(next),
                Phase::Up => {
                    let Some(from) = points(&next).first().copied() else { return stay(idle(&next, tool)) };
                    if geometry::distance(from, at) <= reach { return stay(idle(&next, tool)); }
                    finished(&next, tool, plan::window_between(building, next.target, from, at, locale))
                }
            }
        }
        Tool::Select => {
            next.cursor = pointer.at.to_vec();
            match phase {
                Phase::Down => {
                    next = idle(&next, tool);
                    let targets = Targets::of(building, selection.iter().copied());
                    if targets.is_empty() { return stay(next); }
                    next.held = true;
                    next.points = pointer.at.to_vec();
                    next.cursor = pointer.at.to_vec();
                    let near = plan::corners(building, &targets).into_iter().map(|(element, corner, at)| (geometry::distance(at, pointer.at), element, corner)).filter(|(distance, _, _)| *distance <= reach).min_by(|a, b| a.0.total_cmp(&b.0));
                    match near {
                        Some((_, element, corner)) => (next.grab, next.target, next.corner) = ("corner".to_string(), element, corner as u32),
                        None => next.grab = "move".to_string(),
                    }
                    stay(next)
                }
                Phase::Move => stay(if next.held { next } else { idle(&next, tool) }),
                Phase::Up => {
                    let still = points(&next).first().is_none_or(|from| geometry::distance(*from, pointer.at) <= reach / 2.0);
                    if !next.held || still { return stay(idle(&next, tool)); }
                    match dragged(&next, building, selection, pointer.at, reach, pointer.free, locale) {
                        Some(outcome) => finished(&next, tool, outcome),
                        None => stay(idle(&next, tool)),
                    }
                }
            }
        }
    }
}

/// ✅️ Closes the footprint being drawn (Enter, or a click on its first point).
pub fn commit(state: &State, building: &Building, locale: Locale) -> Step {
    if state.tool != DRAW_ZONE_UTILITY { return Step { state: state.clone(), commit: None }; }
    let state = &held_state(state, building, Tool::DrawZone);
    if state.points.is_empty() { return Step { state: state.clone(), commit: None }; }
    finished(state, Tool::DrawZone, plan::draw_zone(building, &footprint(&points(state)), state.base, height_of(state), None, locale))
}

/// ⌨️ Adds a typed footprint corner, absolute or from the last one.
pub fn typed_point(state: &State, building: &Building, x: f64, y: f64, relative: bool) -> Step {
    let mut next = held_state(state, building, Tool::DrawZone);
    let last = points(&next).last().copied().filter(|_| relative);
    let at = [x + last.map_or(0.0, |point| point[0]), y + last.map_or(0.0, |point| point[1]), next.base];
    next.problem.clear();
    if !geometry::finite(&[at]) { next.problem = Refusal::NotFinite.code().to_string(); } else { next.points.extend(at); next.cursor = at.to_vec(); }
    stamped(Step { state: next, commit: None }, building)
}

/// 📐️ The plane the host intersects the pointer with, and which presses belong to the gesture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Engagement {
    None,
    Everywhere { origin: P3, x_axis: P3, y_axis: P3 },
    OnSelection { origin: P3, x_axis: P3, y_axis: P3 },
}

fn level(elevation: f64) -> (P3, P3, P3) { ([0.0, 0.0, elevation], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]) }

/// 🕹️ How the window arms the host's engagement pointer for the armed tool and the selection.
pub fn engagement(state: &State, building: &Building, tool: Tool, selection: &[u32]) -> Engagement {
    match tool {
        Tool::DrawZone => { let (origin, x_axis, y_axis) = level(if state.tool == DRAW_ZONE_UTILITY { state.base } else { 0.0 }); Engagement::Everywhere { origin, x_axis, y_axis } }
        Tool::DrawWindow => match upright_selection(building, selection).and_then(|wall| plan::wall_frame(building, wall).ok()) {
            Some((frame, _, _)) => Engagement::OnSelection { origin: frame.origin, x_axis: frame.u, y_axis: frame.v },
            None => Engagement::None,
        },
        Tool::Select => {
            let targets = Targets::of(building, selection.iter().copied());
            if targets.is_empty() { return Engagement::None; }
            if targets.zones.is_empty() && targets.faces.is_empty() {
                let host = targets.windows.first().and_then(|id| building.aperture(*id)).and_then(|window| building.face(window.surface)).and_then(|face| Frame::of(&face.ring));
                if let Some(frame) = host { return Engagement::OnSelection { origin: frame.origin, x_axis: frame.u, y_axis: frame.v }; }
            }
            let low = references(building, &targets).iter().fold(f64::INFINITY, |low, point| low.min(point[2]));
            let (origin, x_axis, y_axis) = level(if low.is_finite() { low } else { 0.0 });
            Engagement::OnSelection { origin, x_axis, y_axis }
        }
    }
}

/// 🫧️ One preview mark; `bad` paints what would be refused.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mark {
    Segment { from: P3, to: P3, bad: bool },
    Point { at: P3, bad: bool },
}

/// 👁️ The preview of the open gesture and the refusal it would meet.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Preview {
    pub marks: Vec<Mark>,
    pub refusal: Option<Refusal>,
}

fn outline(marks: &mut Vec<Mark>, ring: &[P3], closed: bool, bad: bool) {
    marks.extend(ring.windows(2).map(|pair| Mark::Segment { from: pair[0], to: pair[1], bad }));
    if closed && ring.len() > 2 { marks.push(Mark::Segment { from: ring[ring.len() - 1], to: ring[0], bad }); }
}

fn prism(marks: &mut Vec<Mark>, outline_points: &[P2], base: f64, height: f64, closed: bool, bad: bool) {
    let ring = |z: f64| -> Vec<P3> { outline_points.iter().map(|point| [point[0], point[1], z]).collect() };
    let (low, high) = (ring(base), ring(base + height));
    outline(marks, &low, closed, bad);
    outline(marks, &high, closed, bad);
    marks.extend(low.iter().zip(&high).map(|(a, b)| Mark::Segment { from: *a, to: *b, bad }));
}

fn changes(marks: &mut Vec<Mark>, before: &Building, after: &Building) {
    for face in after.faces.iter().filter(|face| before.face(face.id).is_none_or(|old| old.ring != face.ring)) { outline(marks, &face.ring, true, false); }
    for window in after.apertures.iter().filter(|window| before.aperture(window.id).is_none_or(|old| old.ring != window.ring)) { outline(marks, &window.ring, true, false); }
}

/// 🎞️ What the window draws over the model for the armed tool, computed on every render from the transient state.
pub fn preview(state: &State, building: &Building, tool: Tool, selection: &[u32], locale: Locale) -> Preview {
    let state = held_state(state, building, tool);
    let mut preview = Preview::default();
    let placed = points(&state);
    let reach = 0.1;
    match tool {
        Tool::DrawZone => {
            let Some(at) = cursor(&state) else { return preview };
            let swept = state.held && placed.len() == 1 && geometry::distance(placed[0], at) > COINCIDENCE_M;
            let mut outline_points = if swept { rectangle_corners(placed[0], at) } else { footprint(&placed) };
            if !swept && placed.last().is_none_or(|last| geometry::distance(*last, at) > COINCIDENCE_M) { outline_points.push([at[0], at[1]]); }
            if outline_points.len() >= 3 { preview.refusal = plan::draw_zone(building, &outline_points, state.base, height_of(&state), None, locale).err(); }
            prism(&mut preview.marks, &outline_points, state.base, height_of(&state), outline_points.len() >= 3, preview.refusal.is_some());
            preview.marks.extend(placed.iter().map(|point| Mark::Point { at: *point, bad: false }));
            preview.marks.push(Mark::Point { at, bad: preview.refusal.is_some() });
        }
        Tool::DrawWindow | Tool::Select => {
            if tool == Tool::Select {
                let targets = Targets::of(building, selection.iter().copied());
                preview.marks.extend(plan::corners(building, &targets).into_iter().map(|(_, _, at)| Mark::Point { at, bad: false }));
            }
            let (true, Some(from), Some(at)) = (state.held, placed.first().copied(), cursor(&state)) else { return preview };
            if geometry::distance(from, at) <= PLANARITY_M { return preview; }
            match dragged(&state, building, selection, at, reach, false, locale) {
                Some(Ok(after)) => changes(&mut preview.marks, building, &after),
                Some(Err(refusal)) => {
                    preview.refusal = Some(refusal);
                    match (state.grab.as_str(), plan::wall_frame(building, state.target)) {
                        ("window", Ok((frame, _, _))) => {
                            let ring: Vec<P3> = Rect::spanning(frame.flat(from), frame.flat(at)).ring().into_iter().map(|point| frame.lift(point)).collect();
                            outline(&mut preview.marks, &ring, true, true);
                        }
                        _ => preview.marks.push(Mark::Segment { from, to: at, bad: true }),
                    }
                }
                None => {}
            }
        }
    }
    preview
}

/// 💬️ The status line of the window: what the next press does, and the problem of the last or the open gesture.
pub fn status(state: &State, building: &Building, tool: Tool, selection: &[u32], locale: Locale) -> (&'static str, Option<&'static str>) {
    let (en, de) = match tool {
        Tool::DrawZone => ("Click the corners and click the first one again (or press Enter), or drag a rectangle. Escape cancels.", "Ecken anklicken und die erste erneut anklicken (oder Eingabetaste), oder ein Rechteck aufziehen. Escape bricht ab."),
        Tool::DrawWindow if upright_selection(building, selection).is_some() => ("Drag a rectangle on the selected wall. Escape cancels.", "Ein Rechteck auf der ausgewählten Wand aufziehen. Escape bricht ab."),
        Tool::DrawWindow => ("Select a wall, then drag a rectangle on it.", "Eine Wand auswählen und dann darauf ein Rechteck aufziehen."),
        Tool::Select => ("Drag the selection to move it, or drag one of its corner points.", "Die Auswahl ziehen, um sie zu verschieben, oder einen ihrer Eckpunkte ziehen."),
    };
    let problem = preview(state, building, tool, selection, locale).refusal.or_else(|| Refusal::ALL.into_iter().find(|refusal| refusal.code() == held_state(state, building, tool).problem));
    (match locale { Locale::En => en, Locale::De => de }, problem.map(|refusal| refusal.message(locale)))
}
