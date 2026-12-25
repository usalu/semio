//! ✏️ The curve tools of the commit runner: closed polygons (rectangles and regular polygons), ellipse, slot, helix and
//! the planar offset of lines and arcs with sharp, round or chamfered corners.
//! @see [`super::perform`]

use super::scene::{add, cross, distance_between, dot, norm, scale, sub, unit, Point};
use super::solid_tools::{number, operands, place};
use super::wires::{chain, curve_object, line_run, run_closed, sampled, Run, CIRCLE_TYPOLOGY, JOINT};
use super::{parse_vec3, CommitOutcome, CommitRefusal, RefusalReason, Request};
use semio_framework_3d_brep_engine::{Brep, BrepKernel, CurvePiece};
use semio_framework_value::DslValue;
use std::f64::consts::{PI, TAU};

const UP: Point = [0.0, 0.0, 1.0];

fn curves(request: &Request<'_, impl Fn(&str) -> String>, runs: &[Run], typology: &str) -> Result<CommitOutcome, CommitRefusal> {
    let created = runs
        .iter()
        .enumerate()
        .map(|(index, run)| {
            let name = if runs.len() == 1 { request.name.clone() } else { request.name.with_part(u32::try_from(index + 1).unwrap_or(u32::MAX)) };
            curve_object(typology, name, run, request.next_id)
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(CommitOutcome::Curves(created))
}

/// ▭ The closed polygon through `points`.
pub fn ring(request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let points: Vec<Point> = request.params.get("points").and_then(DslValue::as_array).map(|points| points.iter().filter_map(parse_vec3).collect()).unwrap_or_default();
    let doubled = points.windows(2).skip(1).fold([0.0; 3], |sum, pair| add(sum, cross(sub(pair[0], points[0]), sub(pair[1], points[0]))));
    if points.len() < 3 || norm(doubled) <= JOINT {
        return Err(RefusalReason::ZeroSize.into());
    }
    curves(request, &[line_run(&points, true)], request.typology)
}

/// 🥚️ The exact ellipse about `center` with its major half axis to `major` and the minor half axis `minor`, level.
pub fn ellipse(request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let (center, major) = (place(request, "center")?, place(request, "major")?);
    let arm = [major[0] - center[0], major[1] - center[1], 0.0];
    let length = norm(arm);
    let minor = number(request, "minor").filter(|minor| *minor > JOINT && length > JOINT).ok_or(RefusalReason::ZeroRadius)?;
    let along = scale(arm, 1.0 / length);
    let aside = cross(UP, along);
    let half = |from: f64| CurvePiece::Arc { center: [0.0; 3], normal: UP, from: [from, 0.0, 0.0], sweep: PI }.as_spline();
    let run: Run = [half(length), half(-length)]
        .into_iter()
        .flatten()
        .map(|piece| match piece {
            CurvePiece::Spline { degree, knots, controls, weights } => CurvePiece::Spline { degree, knots, controls: controls.iter().map(|control| add(center, add(scale(along, control[0]), scale(aside, control[1] * minor / length)))).collect(), weights },
            other => other,
        })
        .collect();
    curves(request, &[run], request.typology)
}

/// 💊️ The slot of `radius` around the segment `start`–`end`: two lines and two half circles.
pub fn slot(request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let (start, end) = (place(request, "start")?, place(request, "end")?);
    let end = [end[0], end[1], start[2]];
    let radius = number(request, "radius").filter(|radius| *radius > JOINT).ok_or(RefusalReason::ZeroRadius)?;
    let along = unit(sub(end, start)).ok_or(RefusalReason::ZeroSize)?;
    let out = scale(cross(UP, along), radius);
    let run = [
        CurvePiece::Line { from: sub(start, out), to: sub(end, out) },
        CurvePiece::Arc { center: end, normal: UP, from: sub(end, out), sweep: PI },
        CurvePiece::Line { from: add(end, out), to: add(start, out) },
        CurvePiece::Arc { center: start, normal: UP, from: add(start, out), sweep: PI },
    ];
    curves(request, &[run.to_vec()], request.typology)
}

/// 🌀️ The helix about the vertical axis through `center`.
pub fn helix(request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let center = place(request, "center")?;
    let radius = number(request, "radius").filter(|radius| *radius > JOINT).ok_or(RefusalReason::ZeroRadius)?;
    let pitch = number(request, "pitch").filter(|pitch| pitch.abs() > JOINT).ok_or(RefusalReason::HelixPitch)?;
    let turns = number(request, "turns").filter(|turns| *turns > JOINT).ok_or(RefusalReason::HelixTurns)?;
    let mut kernel = Brep::new();
    let curve = kernel.helix_curve(center, UP, radius, pitch, turns)?;
    let piece = kernel.spline_piece_sync(&curve)?;
    curves(request, &[vec![piece]], request.typology)
}

/// 📏️ The farthest the lines that stand for the offset of a spline may lie from it, metres; a small spline keeps closer.
pub const SPLINE_TOLERANCE: f64 = 1e-3;

/// 🧭️ A line or arc in the plane of its curve: `turn` is `+1` counterclockwise, `-1` clockwise, `0` for a line.
#[derive(Clone, Copy)]
struct Side {
    from: [f64; 2],
    to: [f64; 2],
    center: [f64; 2],
    turn: f64,
}

/// ↔️ A piece of a raw offset and the least distance from the original at which its points belong to the result.
#[derive(Clone, Copy)]
struct Raw {
    side: Side,
    floor: f64,
}

fn minus(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

fn plus(a: [f64; 2], b: [f64; 2], factor: f64) -> [f64; 2] {
    [a[0] + b[0] * factor, a[1] + b[1] * factor]
}

fn wedge(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

fn inner(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

fn length(a: [f64; 2]) -> f64 {
    a[0].hypot(a[1])
}

impl Side {
    fn line(from: [f64; 2], to: [f64; 2]) -> Self {
        Self { from, to, center: [0.0; 2], turn: 0.0 }
    }

    fn radius(&self) -> f64 {
        length(minus(self.from, self.center))
    }

    /// 🧭️ The unit direction of travel at `at`.
    fn heading(&self, at: [f64; 2]) -> [f64; 2] {
        let along = if self.turn == 0.0 {
            minus(self.to, self.from)
        } else {
            let arm = minus(at, self.center);
            [-arm[1] * self.turn, arm[0] * self.turn]
        };
        plus([0.0; 2], along, 1.0 / length(along))
    }

    /// 📐️ The angle travelled from `from` to `at`.
    fn angle_to(&self, at: [f64; 2]) -> f64 {
        let (a, b) = (minus(self.from, self.center), minus(at, self.center));
        (wedge(a, b).atan2(inner(a, b)) * self.turn).rem_euclid(TAU)
    }

    fn sweep(&self) -> f64 {
        let angle = self.angle_to(self.to);
        if angle <= JOINT { TAU } else { angle }
    }

    /// 📍️ The fraction of the way at which `at`, a point of the support, lies on this side.
    fn fraction(&self, at: [f64; 2]) -> f64 {
        if self.turn == 0.0 {
            let along = minus(self.to, self.from);
            inner(minus(at, self.from), along) / inner(along, along)
        } else {
            self.angle_to(at) / self.sweep()
        }
    }

    fn point(&self, fraction: f64) -> [f64; 2] {
        if self.turn == 0.0 {
            return plus(self.from, minus(self.to, self.from), fraction);
        }
        let (sine, cosine) = (self.sweep() * fraction * self.turn).sin_cos();
        let arm = minus(self.from, self.center);
        [self.center[0] + arm[0] * cosine - arm[1] * sine, self.center[1] + arm[0] * sine + arm[1] * cosine]
    }

    /// 📏️ The distance of `at` from this side.
    fn distance(&self, at: [f64; 2]) -> f64 {
        let ends = length(minus(at, self.from)).min(length(minus(at, self.to)));
        if self.turn == 0.0 {
            let t = self.fraction(at);
            if (0.0..=1.0).contains(&t) { length(minus(at, self.point(t))) } else { ends }
        } else if self.angle_to(at) <= self.sweep() {
            (length(minus(at, self.center)) - self.radius()).abs()
        } else {
            ends
        }
    }

    /// ↔️ The side moved `distance` to its left. An arc moved past its centre comes out mirrored through it, which the
    /// trimming then drops; one moved onto its centre has no length left.
    fn moved(&self, distance: f64) -> Self {
        if self.turn == 0.0 {
            let along = self.heading(self.from);
            let left = [-along[1], along[0]];
            return Self::line(plus(self.from, left, distance), plus(self.to, left, distance));
        }
        let radius = self.radius();
        let next = radius - distance * self.turn;
        if next.abs() <= JOINT {
            return Self::line(self.center, self.center);
        }
        let about = |point: [f64; 2]| plus(self.center, minus(point, self.center), next / radius);
        Self { from: about(self.from), to: about(self.to), ..*self }
    }

    /// ✖️ Where the unbounded supports of two sides meet.
    fn crossings(&self, other: &Self) -> Vec<[f64; 2]> {
        if [self, other].iter().any(|side| side.turn == 0.0 && length(minus(side.from, side.to)) <= JOINT) {
            return Vec::new();
        }
        match (self.turn == 0.0, other.turn == 0.0) {
            (true, true) => {
                let (a, b) = (minus(self.to, self.from), minus(other.to, other.from));
                let across = wedge(a, b);
                if across.abs() <= 1e-12 { Vec::new() } else { vec![plus(self.from, a, wedge(minus(other.from, self.from), b) / across)] }
            }
            (true, false) => {
                let along = self.heading(self.from);
                let foot = plus(self.from, along, inner(minus(other.center, self.from), along));
                let gap = minus(foot, other.center);
                let reach = other.radius().powi(2) - inner(gap, gap);
                if reach < -JOINT { Vec::new() } else { [1.0, -1.0].map(|way| plus(foot, along, way * reach.max(0.0).sqrt())).to_vec() }
            }
            (false, true) => other.crossings(self),
            (false, false) => {
                let between = minus(other.center, self.center);
                let apart = length(between);
                if apart <= JOINT {
                    return Vec::new();
                }
                let (r, s) = (self.radius(), other.radius());
                let along = (r * r - s * s + apart * apart) / (2.0 * apart);
                let reach = r * r - along * along;
                if reach < -JOINT {
                    return Vec::new();
                }
                let unit = [between[0] / apart, between[1] / apart];
                let foot = plus(self.center, unit, along);
                [1.0, -1.0].map(|way| plus(foot, [-unit[1], unit[0]], way * reach.max(0.0).sqrt())).to_vec()
            }
        }
    }
}

/// 🔲️ The corner style of an offset on the side where the moved pieces part.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Corner {
    Sharp,
    Round,
    Chamfer,
}

/// 🚚️ One curve piece moved sideways, with its directions of travel at both ends and the joint it ends on.
struct Moved {
    sides: Vec<Side>,
    start: [f64; 2],
    end: [f64; 2],
    joint: [f64; 2],
    floor: f64,
}

/// ↔️ The moved pieces of a chain with the corners of the parting side filled; where they cross instead they are left
/// running through each other for the trimming.
fn raw_offset(mut moved: Vec<Moved>, closed: bool, distance: f64, corner: Corner) -> Vec<Raw> {
    let reach = distance.abs();
    let mut joins = Vec::new();
    let count = moved.len();
    for at in 0..if closed && count > 1 { count } else { count - 1 } {
        let next = (at + 1) % count;
        let (joint, into, out) = (moved[at].joint, moved[at].end, moved[next].start);
        let turn = wedge(into, out);
        let (Some(last), Some(first)) = (moved[at].sides.last().copied(), moved[next].sides.first().copied()) else { continue };
        let (from, to) = (last.to, first.from);
        if length(minus(from, to)) <= JOINT || turn * distance >= 0.0 {
            continue;
        }
        match corner {
            Corner::Round => joins.push(Raw { side: Side { from, to, center: joint, turn: turn.signum() }, floor: reach }),
            Corner::Chamfer => {
                let half = inner(into, out).clamp(-1.0, 1.0).acos() * 0.5;
                joins.push(Raw { side: Side::line(from, to), floor: reach * half.cos() });
            }
            Corner::Sharp => {
                let near = |point: &[f64; 2]| length(minus(*point, joint));
                match last.crossings(&first).into_iter().min_by(|a, b| near(a).total_cmp(&near(b))) {
                    Some(meet) => {
                        if let Some(last) = moved[at].sides.last_mut() {
                            last.to = meet;
                        }
                        if let Some(first) = moved[next].sides.first_mut() {
                            first.from = meet;
                        }
                    }
                    None => joins.push(Raw { side: Side { from, to, center: joint, turn: turn.signum() }, floor: reach }),
                }
            }
        }
    }
    moved
        .into_iter()
        .flat_map(|piece| {
            let floor = piece.floor;
            piece.sides.into_iter().map(move |side| Raw { side, floor })
        })
        .chain(joins)
        .filter(|raw| length(minus(raw.side.from, raw.side.to)) > JOINT || raw.side.turn != 0.0)
        .collect()
}

/// ✂️ Cuts every raw piece where another one crosses it and keeps the parts that are as far from the original as the offset
/// asks, which removes every loop, local or global.
fn trimmed(raw: &[Raw], original: &[Side]) -> Vec<Side> {
    let mut kept: Vec<Side> = Vec::new();
    for (at, piece) in raw.iter().enumerate() {
        let mut cuts = vec![0.0, 1.0];
        for (_, other) in raw.iter().enumerate().filter(|(index, _)| *index != at) {
            for point in piece.side.crossings(&other.side) {
                let (own, theirs) = (piece.side.fraction(point), other.side.fraction(point));
                if own > 1e-9 && own < 1.0 - 1e-9 && (-1e-9..=1.0 + 1e-9).contains(&theirs) {
                    cuts.push(own);
                }
            }
        }
        cuts.sort_by(f64::total_cmp);
        cuts.dedup_by(|a, b| (*a - *b).abs() <= 1e-9);
        for pair in cuts.windows(2) {
            let middle = piece.side.point((pair[0] + pair[1]) * 0.5);
            let clear = original.iter().all(|side| side.distance(middle) >= piece.floor - 1e-7 * piece.floor.max(1.0));
            let part = Side { from: piece.side.point(pair[0]), to: piece.side.point(pair[1]), ..piece.side };
            let twice = kept.iter().any(|held| length(minus(held.point(0.5), middle)) <= JOINT);
            if clear && !twice && length(minus(part.from, part.to)) > JOINT {
                kept.push(part);
            }
        }
    }
    kept
}

/// 📈️ The points after `from` of lines standing for the curve `at` within `tolerance`.
fn flattened(at: &impl Fn(f64) -> [f64; 2], from: f64, to: f64, tolerance: f64, depth: u32, points: &mut Vec<[f64; 2]>) {
    let chord = Side::line(at(from), at(to));
    let flat = [0.25, 0.5, 0.75].iter().all(|part| chord.distance(at(from + (to - from) * part)) <= tolerance * 0.5);
    if depth >= 3 && (flat || depth >= 9) {
        points.push(chord.to);
        return;
    }
    let middle = (from + to) * 0.5;
    flattened(at, from, middle, tolerance, depth + 1, points);
    flattened(at, middle, to, tolerance, depth + 1, points);
}

/// 🧵️ The lines through the flattened curve `at`, the ones of no length left out.
fn lines_along(at: &impl Fn(f64) -> [f64; 2], tolerance: f64) -> Vec<Side> {
    let mut points = vec![at(0.0)];
    flattened(at, 0.0, 1.0, tolerance, 0, &mut points);
    points.windows(2).filter(|pair| length(minus(pair[1], pair[0])) > JOINT).map(|pair| Side::line(pair[0], pair[1])).collect()
}

/// 🗺️ The unit normal of the plane a run lies in; the vertical for a single straight line or a collinear run.
fn plane_of(run: &[CurvePiece]) -> Result<Point, CommitRefusal> {
    let points = sampled(run);
    let arc = run.iter().find_map(|piece| match piece {
        CurvePiece::Arc { normal, .. } => unit(*normal),
        _ => None,
    });
    let spread = points.windows(2).skip(1).find_map(|pair| unit(cross(sub(pair[0], points[0]), sub(pair[1], points[0]))));
    let normal = arc.or(spread).unwrap_or(UP);
    let normal = if normal[2] < -JOINT { scale(normal, -1.0) } else { normal };
    if points.iter().any(|point| dot(sub(*point, points[0]), normal).abs() > 1e-5) {
        return Err(RefusalReason::CurvesNotCoplanar.into());
    }
    Ok(normal)
}

/// ↔️ The curves of `run` offset by `distance`, positive to the left of its direction seen from the side its normal points
/// to; more than one where the offset falls apart.
fn offset_run(run: &[CurvePiece], distance: f64, corner: Corner) -> Result<Vec<Run>, CommitRefusal> {
    let normal = plane_of(run)?;
    let origin = run[0].start();
    let u = unit(cross([0.0, 1.0, 0.0], normal)).or_else(|| unit(cross(normal, [1.0, 0.0, 0.0]))).ok_or(RefusalReason::DegeneratePlane)?;
    let v = cross(normal, u);
    let flat = |point: Point| [dot(sub(point, origin), u), dot(sub(point, origin), v)];
    let lift = |point: [f64; 2]| add(origin, add(scale(u, point[0]), scale(v, point[1])));
    if let [CurvePiece::Arc { center, sweep, normal: own, from }] = run {
        if (sweep - TAU).abs() <= JOINT {
            let radius = distance_between(*from, *center);
            let next = radius - distance * dot(*own, normal).signum();
            if next <= JOINT {
                return Err(RefusalReason::OffsetCollapses.into());
            }
            return Ok(vec![vec![CurvePiece::Arc { center: *center, normal: *own, from: add(*center, scale(sub(*from, *center), next / radius)), sweep: *sweep }]]);
        }
    }
    let (mut sides, mut moved) = (Vec::new(), Vec::new());
    for piece in run {
        let part = match piece {
            CurvePiece::Line { .. } | CurvePiece::Arc { .. } => {
                let side = match piece {
                    CurvePiece::Arc { center, normal: own, .. } => Side { from: flat(piece.start()), to: flat(piece.end()), center: flat(*center), turn: dot(*own, normal).signum() },
                    _ => Side::line(flat(piece.start()), flat(piece.end())),
                };
                if length(minus(side.from, side.to)) <= JOINT && side.turn == 0.0 {
                    continue;
                }
                sides.push(side);
                Moved { sides: vec![side.moved(distance)], start: side.heading(side.from), end: side.heading(side.to), joint: side.to, floor: distance.abs() }
            }
            CurvePiece::Spline { controls, .. } => {
                let size = controls.iter().map(|control| distance_between(*control, controls[0])).fold(0.0, f64::max);
                let fine = (size * 2.5e-4).clamp(1e-7, SPLINE_TOLERANCE);
                let point = |t: f64| flat(piece.point(t));
                let heading = |t: f64| {
                    let along = minus(point((t + 1e-6).min(1.0)), point((t - 1e-6).max(0.0)));
                    plus([0.0; 2], along, 1.0 / length(along).max(f64::MIN_POSITIVE))
                };
                let aside = |t: f64| {
                    let along = heading(t);
                    plus(point(t), [-along[1], along[0]], distance)
                };
                sides.extend(lines_along(&point, fine * 0.1));
                Moved { sides: lines_along(&aside, fine), start: heading(0.0), end: heading(1.0), joint: point(1.0), floor: (distance.abs() - fine).max(0.0) }
            }
        };
        moved.push(part);
    }
    if moved.is_empty() {
        return Err(RefusalReason::SelectCurve.into());
    }
    let pieces = trimmed(&raw_offset(moved, run_closed(run), distance, corner), &sides);
    if pieces.is_empty() {
        return Err(RefusalReason::OffsetCollapses.into());
    }
    Ok(chain(pieces
        .into_iter()
        .map(|side| vec![if side.turn == 0.0 { CurvePiece::Line { from: lift(side.from), to: lift(side.to) } } else { CurvePiece::Arc { center: lift(side.center), normal: scale(normal, side.turn), from: lift(side.from), sweep: side.sweep() } }])
        .collect()))
}

/// ↔️ Offsets every selected curve by `distance` (positive to its left), with `bothSides` to both sides; the curves stay.
pub fn offset(request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let selected = request.scene.runs(&operands(request, "curves"));
    if selected.is_empty() {
        return Err(RefusalReason::SelectCurve.into());
    }
    let distance = number(request, "distance").filter(|distance| distance.abs() > JOINT).ok_or(RefusalReason::OffsetDistance)?;
    let corner = match request.params.get("corner").and_then(DslValue::as_str) {
        Some("round") => Corner::Round,
        Some("chamfer") => Corner::Chamfer,
        _ => Corner::Sharp,
    };
    let both = super::transforms::flag(request.params, "bothSides")?;
    let mut runs = Vec::new();
    for (_, run) in &selected {
        runs.extend(offset_run(run, distance, corner)?);
        if both {
            runs.extend(offset_run(run, -distance, corner)?);
        }
    }
    let typology = if runs.iter().all(|run| matches!(run.as_slice(), [CurvePiece::Arc { sweep, .. }] if (sweep - TAU).abs() <= JOINT)) { CIRCLE_TYPOLOGY } else { request.typology };
    curves(request, &runs, typology)
}
