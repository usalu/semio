//! 🪄️ Variable stroke width: stops along the arc length, monotone interpolation, the outline rings of a flattened contour
//! and the stop edits of the width tool; twin of `🟦️.ts`. The byte bounds ([`PROFILE_STEP_BYTES`], [`ProfileJob::start_bytes`])
//! are Rust only: TypeScript jobs book no bytes.
use semio_s_artifact_draw_drawing_model::stroke::{StrokeCap, StrokeJoin};

type Point = [f64; 2];

/// 🧱️ The most stops one profile holds.
pub const MAXIMUM_WIDTH_STOPS: usize = 64;
/// ↔️ The closest two stops come when one is added or moved.
pub const WIDTH_STOP_GAP: f64 = 1e-6;
const SAME: f64 = 1e-9;
const STRAIGHT: f64 = 1e-6;
const MAX_DEPTH: u32 = 8;
/// 🧱️ The most lengths a dash pattern holds, as in the plain stroke.
pub const MAXIMUM_DASH_LENGTHS: usize = 1024;
/// 🧱️ The most points all dashes of one contour hold, as in the plain stroke.
pub const DASH_POINT_BUDGET: usize = 65536;
/// 🧱️ The most flattened points of one contour a profile outlines.
pub const MAXIMUM_PROFILE_EDGES: usize = 4096;
/// 🧱️ The most dashes of one contour a profile outlines.
pub const MAXIMUM_PROFILE_DASHES: usize = 2048;
/// 🧱️ The most ring points one profiled contour may paint.
pub const MAXIMUM_PROFILE_POINTS: usize = 65536;
/// 🧱️ The most bytes one [`ProfileJob::step`] allocates: up to 2114 spans twice over, their slice and one ring chunk.
pub const PROFILE_STEP_BYTES: usize = 1 << 20;
const FINEST: f64 = 1.0 / 1024.0;
const ARC_STEPS: f64 = 1024.0;
const COARSER: [f64; 3] = [1.0, 8.0, 64.0];

/// 🎚️ The width at the arc-length fraction `at`: `left` and `right` of the travel direction as factors of half the stroke width.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct WidthStop {
    pub at: f64,
    pub left: f64,
    pub right: f64,
}

/// 📍️ The place on a contour closest to the pointer; `side` is -1 left and 1 right of travel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Location {
    pub at: f64,
    pub distance: f64,
    pub point: Point,
    pub side: f64,
}

/// 🎨️ How the outline ends, turns and is dashed, as the plain stroke does.
#[derive(Clone, Copy, Debug)]
pub struct ProfileStyle<'a> {
    pub width: f64,
    pub cap: StrokeCap,
    pub join: StrokeJoin,
    pub miter_limit: f64,
    pub dash: &'a [f64],
    pub dash_offset: f64,
}

/// ✅️ One to [`MAXIMUM_WIDTH_STOPS`] stops, strictly ascending within 0..1, with finite factors that are not negative.
pub fn validate_width_stops(stops: &[WidthStop]) -> Result<(), &'static str> {
    if stops.is_empty() || stops.len() > MAXIMUM_WIDTH_STOPS { return Err("drawing.document.width-profiles-hold-1-to-64-stops"); }
    if !stops.iter().all(|stop| (0.0..=1.0).contains(&stop.at)) || !stops.windows(2).all(|pair| pair[0].at < pair[1].at) { return Err("drawing.document.width-stops-ascend-within-0-and-1"); }
    if !stops.iter().all(|stop| [stop.left, stop.right].iter().all(|factor| factor.is_finite() && *factor >= 0.0)) { return Err("drawing.document.width-factors-must-be-finite-and-non-negative"); }
    Ok(())
}

fn slope(points: &[(f64, f64)], k: usize) -> f64 {
    let sign = |x: f64| if x < 0.0 { -1.0 } else { 1.0 };
    let (h0, h1) = (points[k].0 - points[k - 1].0, points[k + 1].0 - points[k].0);
    let (s0, s1) = ((points[k].1 - points[k - 1].1) / h0, (points[k + 1].1 - points[k].1) / h1);
    let mean = (s0 * h1 + s1 * h0) / (h0 + h1);
    (sign(s0) + sign(s1)) * s0.abs().min(s1.abs()).min(0.5 * mean.abs())
}

fn tangent_at(points: &[(f64, f64)], k: usize) -> f64 {
    let last = points.len() - 1;
    if k > 0 && k < last { return slope(points, k); }
    let (a, b) = if k == 0 { (0, 1) } else { (last - 1, last) };
    let chord = (points[b].1 - points[a].1) / (points[b].0 - points[a].0);
    if points.len() == 2 { return chord; }
    (3.0 * chord - slope(points, if k == 0 { 1 } else { last - 1 })) / 2.0
}

fn interpolate(points: &[(f64, f64)], at: f64) -> f64 {
    let last = points.len() - 1;
    if at <= points[0].0 { return points[0].1; }
    if at >= points[last].0 { return points[last].1; }
    let k = points.iter().rposition(|point| point.0 <= at).unwrap_or(0).min(last - 1);
    let h = points[k + 1].0 - points[k].0;
    let u = (at - points[k].0) / h;
    let v = 1.0 - u;
    let (a, b) = (points[k].1 + h * tangent_at(points, k) / 3.0, points[k + 1].1 - h * tangent_at(points, k + 1) / 3.0);
    v * v * v * points[k].1 + 3.0 * v * v * u * a + 3.0 * v * u * u * b + u * u * u * points[k + 1].1
}

/// 🌊️ The `[left, right]` factors at `at`, monotone between stops and constant beyond the outer ones. Without a valid
/// profile both are one.
pub fn sample_width(stops: &[WidthStop], at: f64) -> [f64; 2] {
    if validate_width_stops(stops).is_err() || !at.is_finite() { return [1.0, 1.0]; }
    let side = |pick: fn(&WidthStop) -> f64| interpolate(&stops.iter().map(|stop| (stop.at, pick(stop))).collect::<Vec<_>>(), at).max(0.0);
    [side(|stop| stop.left), side(|stop| stop.right)]
}

fn span(a: Point, b: Point) -> f64 { (b[0] - a[0]).hypot(b[1] - a[1]) }

#[derive(Clone, Copy, semio_framework_value::RetireOwned)]
struct Edge {
    from: Point,
    to: Point,
    direction: Point,
    start: f64,
    length: f64,
}

/// 📏️ The edges of a flattened contour without zero-length ones, and their total length.
fn edges(points: &[Point], closed: bool) -> (Vec<Edge>, f64) {
    let mut clean: Vec<Point> = Vec::with_capacity(points.len() + 1);
    for &p in points.iter().filter(|p| p[0].is_finite() && p[1].is_finite()) {
        if clean.last().is_none_or(|&last| span(last, p) > SAME) { clean.push(p); }
    }
    if closed && clean.len() > 1 && span(clean[0], clean[clean.len() - 1]) > SAME { clean.push(clean[0]); }
    let mut total = 0.0;
    let list = clean.windows(2).map(|pair| {
        let length = span(pair[0], pair[1]);
        let edge = Edge { from: pair[0], to: pair[1], direction: [(pair[1][0] - pair[0][0]) / length, (pair[1][1] - pair[0][1]) / length], start: total, length };
        total += length;
        edge
    }).collect();
    (list, total)
}

#[derive(Clone, Copy, semio_framework_value::RetireOwned)]
struct Span {
    s: [f64; 2],
    from: Point,
    to: Point,
    direction: Point,
    half: [[f64; 2]; 2],
}

fn refine(stops: &[WidthStop], half: f64, a: (f64, [f64; 2]), b: (f64, [f64; 2]), depth: u32, tolerance: f64, out: &mut Vec<(f64, [f64; 2])>) {
    let halves = |at: f64| sample_width(stops, at).map(|factor| factor * half);
    let flat = depth >= MAX_DEPTH || b.0 - a.0 <= FINEST || [0.25, 0.5, 0.75].into_iter().all(|share| {
        let inner = halves(a.0 + (b.0 - a.0) * share);
        (0..2).all(|side| (inner[side] - (a.1[side] + (b.1[side] - a.1[side]) * share)).abs() <= tolerance)
    });
    if flat { out.push(b); return; }
    let at = (a.0 + b.0) / 2.0;
    let middle = (at, halves(at));
    refine(stops, half, a, middle, depth + 1, tolerance, out);
    refine(stops, half, middle, b, depth + 1, tolerance, out);
}

fn spans(edge: &Edge, total: f64, stops: &[WidthStop], half: f64, tolerance: f64) -> Vec<Span> {
    let halves = |at: f64| sample_width(stops, at).map(|factor| factor * half);
    let (low, high) = (edge.start / total, (edge.start + edge.length) / total);
    let mut marks = vec![low];
    if validate_width_stops(stops).is_ok() { marks.extend(stops.iter().map(|stop| stop.at).filter(|&at| at > low + SAME && at < high - SAME)); }
    marks.push(high);
    let mut samples = vec![(low, halves(low))];
    for pair in marks.windows(2) {
        refine(stops, half, (pair[0], halves(pair[0])), (pair[1], halves(pair[1])), 0, tolerance, &mut samples);
    }
    let place = |at: f64| { let along = at * total - edge.start; [edge.from[0] + edge.direction[0] * along, edge.from[1] + edge.direction[1] * along] };
    let count = samples.len() - 1;
    samples.windows(2).enumerate().map(|(index, pair)| Span {
        s: [pair[0].0 * total, pair[1].0 * total],
        from: if index == 0 { edge.from } else { place(pair[0].0) },
        to: if index + 1 == count { edge.to } else { place(pair[1].0) },
        direction: edge.direction,
        half: [pair[0].1, pair[1].1],
    }).collect()
}

fn offset(p: Point, direction: Point, h: f64) -> Point { [p[0] - direction[1] * h, p[1] + direction[0] * h] }

fn circular(center: Point, radius: f64, start: f64, sweep: f64, tolerance: f64, out: &mut Vec<Point>) {
    let step = 2.0 * (1.0 - tolerance / radius).max(-1.0).acos();
    let steps = (sweep.abs() / step).ceil().max(2.0).min(ARC_STEPS) as usize;
    out.extend((0..=steps).map(|index| { let angle = start + sweep * index as f64 / steps as f64; [center[0] + radius * angle.cos(), center[1] + radius * angle.sin()] }));
}

/// 🔗️ One side of the vertex between two spans; `side` is -1 left and 1 right.
fn join(previous: &Span, next: &Span, side: f64, style: &ProfileStyle<'_>, tolerance: f64, out: &mut Vec<Point>) {
    let index = usize::from(side > 0.0);
    let p = next.from;
    let (into, away) = (previous.direction, next.direction);
    let (h0, h1) = (previous.half[1][index], next.half[0][index]);
    let (a, b) = (offset(p, into, side * h0), offset(p, away, side * h1));
    if span(a, b) <= SAME { out.push(a); return; }
    let (cross, dot) = (into[0] * away[1] - into[1] * away[0], into[0] * away[0] + into[1] * away[1]);
    let reversal = dot < -1.0 + STRAIGHT;
    if cross.abs() < STRAIGHT && dot > 0.0 { out.extend([a, b]); return; }
    if !reversal && cross * side > 0.0 { out.extend([a, p, b]); return; }
    let even = (h0 - h1).abs() <= SAME;
    match style.join {
        StrokeJoin::Round if even => {
            let sweep = if reversal { -std::f64::consts::PI * side } else { cross.atan2(dot) };
            circular(p, h0, (a[1] - p[1]).atan2(a[0] - p[0]), sweep, tolerance, out);
        }
        StrokeJoin::Miter if even && !reversal && (2.0 / (1.0 + dot)).sqrt() <= style.miter_limit => {
            let h = side * h0 / (1.0 + dot);
            out.extend([a, [p[0] - (into[1] + away[1]) * h, p[1] + (into[0] + away[0]) * h], b]);
        }
        _ => out.extend([a, b]),
    }
}

/// 🧢️ From the side `from * normal` to the opposite one around the end at `p`, bulging towards `forward`.
fn cap(p: Point, direction: Point, half: [f64; 2], forward: f64, style: &ProfileStyle<'_>, tolerance: f64, out: &mut Vec<Point>) {
    let [left, right] = half;
    let radius = (left + right) / 2.0;
    if radius <= SAME { return; }
    match style.cap {
        StrokeCap::Butt => {}
        StrokeCap::Square => {
            let q = [p[0] + direction[0] * radius * forward, p[1] + direction[1] * radius * forward];
            if forward > 0.0 { out.extend([offset(q, direction, -left), offset(q, direction, right)]); } else { out.extend([offset(q, direction, right), offset(q, direction, -left)]); }
        }
        StrokeCap::Round => {
            let center = offset(p, direction, (right - left) / 2.0);
            let normal = [-direction[1], direction[0]];
            let start = (-forward * normal[1]).atan2(-forward * normal[0]);
            circular(center, radius, start, std::f64::consts::PI, tolerance, out);
        }
    }
}

fn dot_outline(p: Point, direction: Point, half: [f64; 2], style: &ProfileStyle<'_>, tolerance: f64) -> Option<Vec<Point>> {
    let radius = (half[0] + half[1]) / 2.0;
    if radius <= SAME { return None; }
    let center = offset(p, direction, (half[1] - half[0]) / 2.0);
    match style.cap {
        StrokeCap::Butt => None,
        StrokeCap::Square => {
            let along = |sign: f64| [center[0] + direction[0] * radius * sign, center[1] + direction[1] * radius * sign];
            Some(vec![offset(along(-1.0), direction, -radius), offset(along(1.0), direction, -radius), offset(along(1.0), direction, radius), offset(along(-1.0), direction, radius)])
        }
        StrokeCap::Round => {
            let mut ring = Vec::new();
            circular(center, radius, 0.0, std::f64::consts::TAU, tolerance, &mut ring);
            ring.pop();
            Some(ring)
        }
    }
}

/// ✂️ One dash as arc lengths; `wrap` is where the last dash of a closed contour begins when it runs on into this first one.
#[derive(Clone, Copy, semio_framework_value::RetireOwned)]
struct Dash {
    from: f64,
    to: f64,
    wrap: Option<f64>,
    direction: Point,
}

enum Dashing {
    Solid,
    Runs(Vec<Dash>),
}

/// 🚥️ The dashes of one contour as the plain stroke cuts them: an odd pattern repeats twice, a pattern without a gap
/// is solid, a zero-length dash stays as a dot and the first and last dash of a closed contour become one.
fn dashing(list: &[Edge], total: f64, closed: bool, dash: &[f64], dash_offset: f64) -> Result<Dashing, &'static str> {
    if dash.len() > MAXIMUM_DASH_LENGTHS || !dash.iter().all(|value| value.is_finite() && *value >= 0.0) || !dash_offset.is_finite() { return Err("drawing.stroke.invalid-dash"); }
    let pattern: Vec<f64> = dash.iter().copied().cycle().take(dash.len() * (1 + dash.len() % 2)).collect();
    let cycle: f64 = pattern.iter().sum();
    if cycle == 0.0 || !pattern.iter().skip(1).step_by(2).any(|gap| *gap > 0.0) { return Ok(Dashing::Solid); }
    let mut at = 0;
    let mut skip = dash_offset.rem_euclid(cycle);
    while skip > 0.0 && skip >= pattern[at] { skip -= pattern[at]; at = (at + 1) % pattern.len(); }
    let mut remaining = pattern[at] - skip;
    let (mut runs, mut painted): (Vec<Dash>, Vec<bool>) = (Vec::new(), Vec::new());
    let (mut edge, mut position, mut points) = (0, 0.0, 0);
    let (mut active, mut first, mut last): (Option<usize>, Option<usize>, Option<usize>) = (None, None, None);
    loop {
        let direction = list.get(edge).or(list.last()).map_or([1.0, 0.0], |edge| edge.direction);
        if remaining == 0.0 {
            if at % 2 == 0 && active.is_none() {
                let here = list.get(edge).map_or(total, |edge| edge.start + position);
                points += 2;
                active = Some(runs.len());
                runs.push(Dash { from: here, to: here, wrap: None, direction });
                painted.push(false);
            }
            at = (at + 1) % pattern.len();
            remaining = pattern[at];
        } else {
            let Some(current) = list.get(edge) else { break };
            let left = current.length - position;
            let take = left.min(remaining);
            let (ends_edge, ends_dash) = (take == left, take == remaining);
            if take > 0.0 && position + take == position { return Err("drawing.stroke.dash-budget"); }
            let from = current.start + position;
            let to = if ends_edge { current.start + current.length } else { from + take };
            if at % 2 == 0 {
                match active {
                    Some(run) => {
                        runs[run].to = to;
                        if painted[run] { points += 1; } else { painted[run] = true; first = first.or(Some(run)); last = Some(run); }
                    }
                    None => {
                        points += 2;
                        active = Some(runs.len());
                        first = first.or(active);
                        last = active;
                        runs.push(Dash { from, to, wrap: None, direction });
                        painted.push(true);
                    }
                }
            } else {
                active = None;
            }
            position += take;
            remaining -= take;
            if ends_dash { at = (at + 1) % pattern.len(); remaining = pattern[at]; }
            if ends_edge { edge += 1; position = 0.0; }
        }
        if points > DASH_POINT_BUDGET { return Err("drawing.stroke.dash-budget"); }
    }
    if list.is_empty() && at % 2 == 0 && active.is_none() { runs.push(Dash { from: 0.0, to: 0.0, wrap: None, direction: [1.0, 0.0] }); }
    if let (true, Some(first), Some(last)) = (closed, first, last) {
        if runs[first].from <= SAME && runs[last].to >= total - SAME {
            if first == last { return Ok(Dashing::Solid); }
            runs[first].wrap = Some(runs[last].from);
            runs.remove(last);
        }
    }
    Ok(Dashing::Runs(runs))
}

/// 🔪️ The part of the spans between two arc lengths, with the widths the whole contour has at the cuts.
fn slice(spans: &[Span], from: f64, to: f64, total: f64, stops: &[WidthStop], half: f64, out: &mut Vec<Span>) {
    let start = spans.partition_point(|item| item.s[1] <= from + SAME);
    for item in spans[start..].iter().take_while(|item| item.s[0] < to - SAME) {
        let (a, b) = (from.max(item.s[0]), to.min(item.s[1]));
        if b - a <= SAME { continue; }
        let mut cut = *item;
        let place = |s: f64| [item.from[0] + item.direction[0] * (s - item.s[0]), item.from[1] + item.direction[1] * (s - item.s[0])];
        if a > item.s[0] { (cut.s[0], cut.from, cut.half[0]) = (a, place(a), sample_width(stops, a / total).map(|factor| factor * half)); }
        if b < item.s[1] { (cut.s[1], cut.to, cut.half[1]) = (b, place(b), sample_width(stops, b / total).map(|factor| factor * half)); }
        out.push(cut);
    }
}

fn arc_steps(radius: f64, sweep: f64, tolerance: f64) -> usize {
    (sweep.abs() / (2.0 * (1.0 - tolerance / radius).max(-1.0).acos())).ceil().max(2.0).min(ARC_STEPS) as usize
}

fn fits(points: &[Point], closed: bool, stops: &[WidthStop], style: &ProfileStyle<'_>, tolerance: f64) -> bool {
    let vertices = points.len() + usize::from(closed);
    if vertices > MAXIMUM_PROFILE_EDGES + 1 { return false; }
    let factor = if validate_width_stops(stops).is_ok() { stops.iter().flat_map(|stop| [stop.left, stop.right]).fold(0.0, f64::max) } else { 1.0 };
    let radius = (style.width / 2.0 * factor).max(SAME);
    let cycle = style.dash.iter().sum::<f64>() * (1 + style.dash.len() % 2) as f64;
    let (mut length, mut joins) = (0.0, 0);
    for k in 1..vertices {
        let (a, b, c) = (points[k - 1], points[k % points.len()], points[(k + 1) % points.len()]);
        let step = span(a, b);
        if step.is_finite() { length += step; }
        let sweep = if k + 1 < vertices || closed { ((b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0])).atan2((b[0] - a[0]) * (c[0] - b[0]) + (b[1] - a[1]) * (c[1] - b[1])) } else { 0.0 };
        joins += if style.join == StrokeJoin::Round && sweep.is_finite() { arc_steps(radius, sweep, tolerance) + 4 } else { 6 };
    }
    let dashes = if cycle > 0.0 { (length / cycle + 2.0) * (style.dash.len() * (1 + style.dash.len() % 2) / 2) as f64 } else { 0.0 };
    if !(dashes <= MAXIMUM_PROFILE_DASHES as f64) { return false; }
    let dashes = dashes.ceil() as usize;
    let caps = if style.cap == StrokeCap::Round { arc_steps(radius, std::f64::consts::PI, tolerance) + 1 } else { 2 };
    let spans = vertices + MAXIMUM_WIDTH_STOPS + 1 + (2.0 / FINEST) as usize + 2 * dashes;
    4 * spans + joins + 2 * caps * (dashes + 1) <= MAXIMUM_PROFILE_POINTS
}

/// 🪚️ Drops points closer than `tolerance` to the last kept one, so no dropped point is farther than that from the result.
fn thin(points: &[Point], tolerance: f64) -> Vec<Point> {
    let finite = |p: &Point| p[0].is_finite() && p[1].is_finite();
    let mut output: Vec<Point> = Vec::new();
    for &p in points.iter().filter(|p| finite(p)) {
        if output.len() > MAXIMUM_PROFILE_EDGES + 1 { break; }
        if output.last().is_none_or(|&last| span(last, p) > tolerance) { output.push(p); }
    }
    if let (Some(&last), Some(&kept)) = (points.last(), output.last()) {
        if finite(&last) && span(kept, last) > SAME { output.push(last); }
    }
    output
}

/// 🪜️ The contour and tolerance a profile is outlined with: as flattened, else coarser, else `None` for the plain stroke.
/// Linear in the points; allocates at most one copy of up to [`MAXIMUM_PROFILE_EDGES`] of them.
pub fn profile_plan(points: &[Point], closed: bool, stops: &[WidthStop], style: &ProfileStyle<'_>, tolerance: f64) -> Option<(Vec<Point>, f64)> {
    let slack = if tolerance > 0.0 && tolerance.is_finite() { tolerance } else { 0.05 };
    COARSER.into_iter().find_map(|factor| {
        let tolerance = slack * factor;
        if factor == 1.0 { return fits(points, closed, stops, style, tolerance).then(|| (points.to_vec(), tolerance)); }
        let candidate = thin(points, tolerance);
        fits(&candidate, closed, stops, style, tolerance).then_some((candidate, tolerance))
    })
}

#[derive(Clone, Copy, Default, semio_framework_value::RetireOwned)]
struct Range {
    first: usize,
    count: usize,
    from: f64,
    to: f64,
}

#[derive(Clone, Copy, semio_framework_value::RetireOwned)]
struct Ring {
    ranges: [Range; 2],
    looped: bool,
    side: f64,
    run: Option<Dash>,
}

/// ⏱️ The rings of one planned contour, one edge of one side per step; twin of `ProfileJob` in `🟦️.ts`.
#[derive(semio_framework_value::RetireOwned)]
pub struct ProfileJob {
    points: Vec<Point>,
    closed: bool,
    stops: Vec<WidthStop>,
    width: f64,
    cap: StrokeCap,
    join: StrokeJoin,
    miter_limit: f64,
    tolerance: f64,
    list: Vec<Edge>,
    total: f64,
    rings: Vec<Ring>,
    ring: usize,
    stage: u8,
    cursor: usize,
    near: Option<Span>,
    first: Option<Span>,
    last: Option<Span>,
    head: Option<Point>,
    tail: Point,
    held: Vec<Point>,
    early: Vec<Point>,
    count: usize,
    output: Vec<Point>,
}

impl ProfileJob {
    /// 🧮️ An upper bound of the bytes [`ProfileJob::new`] allocates for `points`: the cleaned points, their edges, and the
    /// dashes and rings of [`MAXIMUM_PROFILE_DASHES`].
    pub fn start_bytes(points: usize) -> usize { (points + 1).saturating_mul(std::mem::size_of::<Edge>() + std::mem::size_of::<Point>()) + MAXIMUM_PROFILE_DASHES * (std::mem::size_of::<Ring>() + 2 * std::mem::size_of::<Dash>()) }

    /// 🚀️ Takes the points and tolerance of [`profile_plan`]; refuses only an invalid dash pattern or too many dashes.
    pub fn new(points: Vec<Point>, closed: bool, stops: Vec<WidthStop>, style: &ProfileStyle<'_>, tolerance: f64) -> Result<Self, &'static str> {
        let (list, total) = edges(&points, closed);
        let mut job = Self { points, closed, stops, width: style.width, cap: style.cap, join: style.join, miter_limit: style.miter_limit, tolerance, list, total, rings: Vec::new(), ring: 0, stage: 0, cursor: 0, near: None, first: None, last: None, head: None, tail: [0.0; 2], held: Vec::new(), early: Vec::new(), count: 0, output: Vec::new() };
        if !(style.width > 0.0 && style.width.is_finite()) || job.list.is_empty() && !job.points.first().is_some_and(|p| p[0].is_finite() && p[1].is_finite()) { return Ok(job); }
        let ring = |ranges: [Range; 2], looped: bool, side: f64, run: Option<Dash>| Ring { ranges, looped, side, run };
        match dashing(&job.list, total, closed, style.dash, style.dash_offset)? {
            dashes if job.list.is_empty() => {
                if matches!(&dashes, Dashing::Solid) || matches!(&dashes, Dashing::Runs(runs) if !runs.is_empty()) { job.rings.push(ring([Range::default(); 2], false, 0.0, Some(Dash { from: 0.0, to: 0.0, wrap: None, direction: [1.0, 0.0] }))); }
            }
            Dashing::Solid => {
                let ranges = [job.range(0.0, total), Range::default()];
                if closed { job.rings.extend([ring(ranges, true, -1.0, None), ring(ranges, true, 1.0, None)]); } else { job.rings.push(ring(ranges, false, 0.0, None)); }
            }
            Dashing::Runs(runs) => {
                job.rings.reserve_exact(runs.len());
                for run in runs {
                    let ranges = match run.wrap { Some(wrap) => [job.range(wrap, total), job.range(run.from, run.to)], None => [job.range(run.from, run.to), Range::default()] };
                    job.rings.push(ring(ranges, false, 0.0, Some(run)));
                }
            }
        }
        Ok(job)
    }

    fn range(&self, from: f64, to: f64) -> Range {
        let first = self.list.partition_point(|edge| edge.start + edge.length <= from + SAME);
        Range { first, count: self.list.partition_point(|edge| edge.start < to - SAME).saturating_sub(first), from, to }
    }

    fn halves(&self, s: f64) -> [f64; 2] { sample_width(&self.stops, if self.total > 0.0 { s / self.total } else { 0.0 }).map(|factor| factor * self.width / 2.0) }

    fn style(&self) -> ProfileStyle<'static> { ProfileStyle { width: self.width, cap: self.cap, join: self.join, miter_limit: self.miter_limit, dash: &[], dash_offset: 0.0 } }

    fn spans_at(&self, ranges: &[Range; 2], mut k: usize) -> Vec<Span> {
        for range in ranges {
            if k >= range.count { k -= range.count; continue; }
            let mut output = Vec::new();
            slice(&spans(&self.list[range.first + k], self.total, &self.stops, self.width / 2.0, self.tolerance), range.from, range.to, self.total, &self.stops, self.width / 2.0, &mut output);
            return output;
        }
        Vec::new()
    }

    fn release(&mut self, point: Point) {
        self.count += 1;
        if self.count > 3 { self.output.push(point); return; }
        self.early.push(point);
        if self.count == 3 { self.output.extend_from_slice(&self.early); }
    }

    fn emit(&mut self, point: Point) {
        let Some(head) = self.head else {
            (self.head, self.tail, self.count) = (Some(point), point, 1);
            self.early.clear();
            self.early.push(point);
            return;
        };
        if span(self.tail, point) <= SAME { return; }
        self.tail = point;
        if span(head, point) <= SAME { self.held.push(point); return; }
        for held in std::mem::take(&mut self.held) { self.release(held); }
        self.release(point);
    }

    fn joined(&mut self, previous: &Span, next: &Span, side: f64) {
        let mut out = Vec::new();
        join(previous, next, side, &self.style(), self.tolerance, &mut out);
        if side > 0.0 { out.reverse(); }
        for p in out { self.emit(p); }
    }

    fn closing_span(&self) -> Span {
        let edge = self.list[self.list.len() - 1];
        Span { s: [0.0; 2], from: edge.from, to: edge.to, direction: edge.direction, half: [[0.0; 2], self.halves(self.total)] }
    }

    fn side(&mut self, ring: &Ring, side: f64) {
        let (count, back) = (ring.ranges[0].count + ring.ranges[1].count, side > 0.0);
        let index = usize::from(back);
        if self.cursor < count {
            let all = self.spans_at(&ring.ranges, if back { count - 1 - self.cursor } else { self.cursor });
            self.cursor += 1;
            let (Some(&first), Some(&last)) = (all.first(), all.last()) else { return };
            if !back {
                match self.near {
                    Some(near) => self.joined(&near, &first, side),
                    None if ring.looped => { let closing = self.closing_span(); self.joined(&closing, &first, side); }
                    None => self.emit(offset(first.from, first.direction, side * first.half[0][index])),
                }
                for pair in all.windows(2) { self.joined(&pair[0], &pair[1], side); }
                self.first.get_or_insert(first);
                (self.last, self.near) = (Some(last), Some(last));
            } else {
                match self.near {
                    Some(near) => self.joined(&last, &near, side),
                    None if !ring.looped => self.emit(offset(last.to, last.direction, side * last.half[1][index])),
                    None => {}
                }
                for pair in all.windows(2).rev() { self.joined(&pair[0], &pair[1], side); }
                self.near = Some(first);
            }
            return;
        }
        if let Some(near) = self.near {
            if !back && !ring.looped { self.emit(offset(near.to, near.direction, side * near.half[1][index])); }
            if back {
                if ring.looped { let closing = self.closing_span(); self.joined(&closing, &near, side); } else { self.emit(offset(near.from, near.direction, side * near.half[0][index])); }
            }
        }
        (self.near, self.cursor) = (None, 0);
        self.stage = if ring.looped { 4 } else { self.stage + 1 };
    }

    fn dot(&mut self, run: Dash) {
        let found = if self.list.is_empty() { Some((self.points[0], [1.0, 0.0])) } else { position_on(&self.points, self.closed, run.from / self.total) };
        let Some((p, direction)) = found else { return };
        let direction = if self.list.is_empty() { direction } else { run.direction };
        if let Some(dot) = dot_outline(p, direction, self.halves(run.from), &self.style(), self.tolerance) {
            self.output = dot;
            self.count = 3;
        }
    }

    fn capped(&mut self, span: Option<Span>, end: bool) {
        let Some(span) = span else { return };
        let (at, half, forward) = if end { (span.to, span.half[1], 1.0) } else { (span.from, span.half[0], -1.0) };
        let mut out = Vec::new();
        cap(at, span.direction, half, forward, &self.style(), self.tolerance, &mut out);
        for p in out { self.emit(p); }
    }

    /// ▶️ Appends the next points to `points`; `Some(true)` closes their ring, `None` once every ring is done.
    pub fn step(&mut self, points: &mut Vec<Point>) -> Option<bool> {
        let ring = *self.rings.get(self.ring)?;
        self.output.clear();
        if ring.looped { self.side(&ring, ring.side); } else {
            match self.stage {
                0 => {
                    self.side(&ring, -1.0);
                    if self.stage == 1 && self.first.is_none() {
                        if let Some(run) = ring.run { self.dot(run); }
                        self.stage = 4;
                    }
                }
                1 => { self.capped(self.last, true); self.stage = 2; }
                2 => self.side(&ring, 1.0),
                _ => { self.capped(self.first, false); self.stage = 4; }
            }
        }
        points.append(&mut self.output);
        let ended = self.stage == 4;
        if ended {
            self.ring += 1;
            (self.stage, self.cursor, self.count) = (0, 0, 0);
            (self.near, self.first, self.last, self.head) = (None, None, None, None);
            self.held.clear();
            self.early.clear();
        }
        Some(ended)
    }
}

/// ⭕️ The rings a flattened contour paints with a width profile, to fill with the nonzero rule: one ring for an open
/// contour or a dash, two opposed rings for a closed one. An empty or invalid profile gives the plain stroke, as does a
/// contour beyond the limits of [`profile_plan`]; an invalid dash pattern and too many plain dashes are refused.
pub fn profile_outline(points: &[Point], closed: bool, stops: &[WidthStop], style: &ProfileStyle<'_>, tolerance: f64) -> Result<Vec<Vec<Point>>, &'static str> {
    let (points, stops, tolerance) = match profile_plan(points, closed, stops, style, tolerance) {
        Some((points, tolerance)) => (points, stops.to_vec(), tolerance),
        None => (points.to_vec(), Vec::new(), if tolerance > 0.0 && tolerance.is_finite() { tolerance } else { 0.05 }),
    };
    let mut job = ProfileJob::new(points, closed, stops, style, tolerance)?;
    let (mut rings, mut ring) = (Vec::new(), Vec::new());
    while let Some(ended) = job.step(&mut ring) {
        if ended && !ring.is_empty() { rings.push(std::mem::take(&mut ring)); }
    }
    Ok(rings)
}

/// 🧿️ The point and travel direction at the arc-length fraction `at`.
pub fn position_on(points: &[Point], closed: bool, at: f64) -> Option<(Point, Point)> {
    let (list, total) = edges(points, closed);
    let target = if at.is_finite() { at.clamp(0.0, 1.0) * total } else { return None };
    let edge = list.iter().find(|edge| edge.start + edge.length >= target - SAME).or(list.last())?;
    let along = (target - edge.start).clamp(0.0, edge.length);
    Some(([edge.from[0] + edge.direction[0] * along, edge.from[1] + edge.direction[1] * along], edge.direction))
}

/// 🎯️ The place of the contour under the pointer.
pub fn locate(points: &[Point], closed: bool, pointer: Point) -> Option<Location> {
    if !pointer.iter().all(|value| value.is_finite()) { return None; }
    let (list, total) = edges(points, closed);
    list.iter().map(|edge| {
        let along = ((pointer[0] - edge.from[0]) * edge.direction[0] + (pointer[1] - edge.from[1]) * edge.direction[1]).clamp(0.0, edge.length);
        let point = [edge.from[0] + edge.direction[0] * along, edge.from[1] + edge.direction[1] * along];
        let cross = edge.direction[0] * (pointer[1] - point[1]) - edge.direction[1] * (pointer[0] - point[0]);
        Location { at: (edge.start + along) / total, distance: span(point, pointer), point, side: if cross < 0.0 { -1.0 } else { 1.0 } }
    }).min_by(|a, b| a.distance.total_cmp(&b.distance))
}

/// 🤲️ Per stop the handle points on the contour, on the left tip and on the right tip.
pub fn width_handles(points: &[Point], closed: bool, width: f64, stops: &[WidthStop]) -> Vec<[Point; 3]> {
    stops.iter().filter_map(|stop| {
        let (p, direction) = position_on(points, closed, stop.at)?;
        Some([p, offset(p, direction, -stop.left * width / 2.0), offset(p, direction, stop.right * width / 2.0)])
    }).collect()
}

/// 🔎️ The stop within `reach` (an arc-length fraction) of `at`.
pub fn nearest_stop(stops: &[WidthStop], at: f64, reach: f64) -> Option<usize> {
    stops.iter().enumerate().map(|(index, stop)| (index, (stop.at - at).abs())).filter(|(_, distance)| *distance <= reach).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(index, _)| index)
}

/// ➕️ A stop with the width the profile has there. On an existing stop the list is unchanged and that stop is answered;
/// a full or invalid list and a position that is not a number answer `None`.
pub fn add_width_stop(stops: &[WidthStop], at: f64) -> Option<(Vec<WidthStop>, usize)> {
    if !at.is_finite() || (!stops.is_empty() && validate_width_stops(stops).is_err()) { return None; }
    let at = at.clamp(0.0, 1.0);
    if let Some(index) = nearest_stop(stops, at, WIDTH_STOP_GAP) { return Some((stops.to_vec(), index)); }
    if stops.len() >= MAXIMUM_WIDTH_STOPS { return None; }
    let [left, right] = sample_width(stops, at);
    let index = stops.iter().filter(|stop| stop.at < at).count();
    let mut output = stops.to_vec();
    output.insert(index, WidthStop { at, left, right });
    Some((output, index))
}

/// ↔️ Slides a stop, stopping short of its neighbours.
pub fn move_width_stop(stops: &[WidthStop], index: usize, at: f64) -> Vec<WidthStop> {
    let mut output = stops.to_vec();
    if index >= stops.len() || !at.is_finite() { return output; }
    let low = index.checked_sub(1).map_or(0.0, |previous| stops[previous].at + WIDTH_STOP_GAP);
    let high = stops.get(index + 1).map_or(1.0, |next| next.at - WIDTH_STOP_GAP);
    if low <= high { output[index].at = at.clamp(low, high); }
    output
}

/// 🎚️ Sets the factors of a stop; negative ones become zero, ones that are not numbers change nothing.
pub fn resize_width_stop(stops: &[WidthStop], index: usize, left: f64, right: f64) -> Vec<WidthStop> {
    let mut output = stops.to_vec();
    if let Some(stop) = output.get_mut(index) {
        if left.is_finite() { stop.left = left.max(0.0); }
        if right.is_finite() { stop.right = right.max(0.0); }
    }
    output
}

/// ➖️ Removes a stop; an empty answer means the stroke has no profile any more.
pub fn remove_width_stop(stops: &[WidthStop], index: usize) -> Vec<WidthStop> {
    stops.iter().enumerate().filter(|(at, _)| *at != index).map(|(_, stop)| *stop).collect()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
