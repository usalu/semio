//! ↔️ One-sided offset of open paths as open paths: true normals, joins at real corners, and everything closer to the source
//! than the distance removed; twin of `🟦️.ts`. A positive distance lies on the right of travel as seen on screen.
use semio_s_artifact_draw_drawing_model::stroke::StrokeJoin;
use semio_s_artifact_draw_drawing_model::PathSegment;

type Point = [f64; 2];

/// 🧱️ The most offset vertices one job holds.
pub const PARALLEL_POINT_CAPACITY: usize = 8192;
const MITER_LIMIT: f64 = 4.0;
const MAX_DEPTH: u32 = 12;
const SAME: f64 = 1e-9;
const STRAIGHT: f64 = 1e-6;

#[derive(Clone, Copy)]
struct Sample {
    p: Point,
    t: Point,
}

/// 🧵️ One open subpath: its sampled source, its raw offset with the clearance each raw edge needs, and the parts kept.
#[derive(semio_framework_value::RetireOwned)]
struct Track {
    source: Vec<Point>,
    raw: Vec<Point>,
    clearance: Vec<f64>,
    runs: Vec<Vec<Point>>,
    reaches_end: bool,
}

fn span(a: Point, b: Point) -> f64 { (b[0] - a[0]).hypot(b[1] - a[1]) }
fn lerp(a: Point, b: Point, t: f64) -> Point { [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t] }
fn unit(a: Point, b: Point) -> Option<Point> {
    let length = span(a, b);
    (length > SAME).then(|| [(b[0] - a[0]) / length, (b[1] - a[1]) / length])
}
fn reach(p: Point, t: Point, h: f64) -> Point { [p[0] - t[1] * h, p[1] + t[0] * h] }

fn to_segment(point: Point, a: Point, b: Point) -> f64 {
    let (x, y) = (b[0] - a[0], b[1] - a[1]);
    let square = x * x + y * y;
    let along = if square > 0.0 { (((point[0] - a[0]) * x + (point[1] - a[1]) * y) / square).clamp(0.0, 1.0) } else { 0.0 };
    span([a[0] + x * along, a[1] + y * along], point)
}

fn entry(curve: &[Point; 4], t: f64) -> Sample {
    let u = 1.0 - t;
    let [a, b, c, d] = *curve;
    let p: Point = std::array::from_fn(|k| u * u * u * a[k] + 3.0 * u * u * t * b[k] + 3.0 * u * t * t * c[k] + t * t * t * d[k]);
    let rate: Point = std::array::from_fn(|k| u * u * (b[k] - a[k]) + 2.0 * u * t * (c[k] - b[k]) + t * t * (d[k] - c[k]));
    let near: Point = std::array::from_fn(|k| if t < 0.5 { c[k] - a[k] } else { d[k] - b[k] });
    Sample { p, t: unit([0.0; 2], rate).or_else(|| unit([0.0; 2], near)).or_else(|| unit(a, d)).unwrap_or([1.0, 0.0]) }
}

fn split(curve: &[Point; 4], from: (f64, Sample), to: (f64, Sample), depth: u32, distance: f64, tolerance: f64, out: &mut Vec<Sample>) {
    let (a, b) = (from.1, to.1);
    let flat = depth >= MAX_DEPTH || out.len() >= PARALLEL_POINT_CAPACITY || [0.25, 0.5, 0.75].into_iter().all(|share| {
        let inner = entry(curve, from.0 + (to.0 - from.0) * share);
        to_segment(inner.p, a.p, b.p) <= tolerance && to_segment(reach(inner.p, inner.t, distance), reach(a.p, a.t, distance), reach(b.p, b.t, distance)) <= tolerance
    });
    if flat { out.push(b); return; }
    let at = (from.0 + to.0) / 2.0;
    let middle = (at, entry(curve, at));
    split(curve, from, middle, depth + 1, distance, tolerance, out);
    split(curve, middle, to, depth + 1, distance, tolerance, out);
}

fn sampled(start: Point, edges: &[PathSegment], distance: f64, tolerance: f64) -> Vec<Sample> {
    let mut out = Vec::new();
    let mut pen = start;
    for part in crate::flatten_curve_segments(&std::iter::once(PathSegment::Move { to: start }).chain(edges.iter().cloned()).collect::<Vec<_>>()) {
        let curve = match part {
            PathSegment::Line { to } => {
                if let Some(t) = unit(pen, to) { out.extend([Sample { p: pen, t }, Sample { p: to, t }]); }
                pen = to;
                continue;
            }
            PathSegment::Quad { ctrl, to } => [pen, lerp(pen, ctrl, 2.0 / 3.0), lerp(to, ctrl, 2.0 / 3.0), to],
            PathSegment::Cubic { ctrl1, ctrl2, to } => [pen, ctrl1, ctrl2, to],
            _ => continue,
        };
        pen = curve[3];
        if curve.iter().all(|&p| span(p, curve[0]) <= SAME) { continue; }
        out.push(entry(&curve, 0.0));
        for quarter in 0..4 {
            let (from, to) = (f64::from(quarter) / 4.0, f64::from(quarter + 1) / 4.0);
            split(&curve, (from, entry(&curve, from)), (to, entry(&curve, to)), 0, distance, tolerance, &mut out);
        }
    }
    out
}

/// 🧶️ The raw offset with a clearance per edge: the full distance, except for a bevel, which cuts inside it by design.
fn raw(samples: &[Sample], distance: f64, join: StrokeJoin, tolerance: f64, slack: f64) -> Track {
    let mut corners: Vec<(Point, Point, Point)> = Vec::new();
    for sample in samples {
        match corners.last_mut() {
            Some(last) if span(last.0, sample.p) <= SAME => last.2 = sample.t,
            _ => corners.push((sample.p, sample.t, sample.t)),
        }
    }
    let size = distance.abs();
    let full = size - slack;
    let mut track = Track { source: corners.iter().map(|corner| corner.0).collect(), raw: Vec::new(), clearance: Vec::new(), runs: Vec::new(), reaches_end: false };
    let count = corners.len();
    let add = |track: &mut Track, p: Point, clearance: f64| {
        if !track.raw.is_empty() { track.clearance.push(clearance); }
        track.raw.push(p);
    };
    for (index, &(p, into, out)) in corners.iter().enumerate() {
        let ends = index == 0 || index + 1 == count;
        let (into, out) = if index == 0 { (out, out) } else if ends { (into, into) } else { (into, out) };
        let (a, b) = (reach(p, into, distance), reach(p, out, distance));
        let (cross, dot) = (into[0] * out[1] - into[1] * out[0], into[0] * out[0] + into[1] * out[1]);
        let reversal = dot < -1.0 + STRAIGHT;
        if cross.abs() < STRAIGHT && dot > 0.0 {
            add(&mut track, a, full);
            continue;
        }
        let miter = [p[0] - (into[1] + out[1]) * distance / (1.0 + dot), p[1] + (into[0] + out[0]) * distance / (1.0 + dot)];
        if !reversal && cross * distance > 0.0 {
            let overshoot = size * (cross.atan2(dot).abs() / 2.0).tan();
            let room = span(corners[index - 1].0, p).min(span(p, corners[index + 1].0)) / 2.0;
            if overshoot <= room { add(&mut track, miter, full); } else { add(&mut track, a, full); add(&mut track, b, full); }
        } else if join == StrokeJoin::Round && size > 0.0 {
            let sweep = if reversal { -std::f64::consts::PI * distance.signum() } else { cross.atan2(dot) };
            let start = (a[1] - p[1]).atan2(a[0] - p[0]);
            let steps = (sweep.abs() / (2.0 * (1.0 - tolerance / size).max(-1.0).acos())).ceil().max(1.0).min(1024.0) as u32;
            for step in 0..=steps {
                let angle = start + sweep * f64::from(step) / f64::from(steps);
                add(&mut track, [p[0] + size * angle.cos(), p[1] + size * angle.sin()], full);
            }
        } else if join == StrokeJoin::Miter && !reversal && (2.0 / (1.0 + dot)).sqrt() <= MITER_LIMIT {
            add(&mut track, a, full);
            add(&mut track, miter, full);
            add(&mut track, b, full);
        } else {
            add(&mut track, a, full);
            add(&mut track, b, size * ((1.0 + dot).max(0.0) / 2.0).sqrt() - slack);
        }
    }
    track
}

/// 🚧️ The parameter interval of the edge `p0 p1` closer than `radius` to the segment `a b`; the set is convex, so it is one.
fn inside(p0: Point, p1: Point, a: Point, b: Point, radius: f64) -> Option<(f64, f64)> {
    if (0..2).any(|k| p0[k].max(p1[k]) < a[k].min(b[k]) - radius || p0[k].min(p1[k]) > a[k].max(b[k]) + radius) { return None; }
    let d = [p1[0] - p0[0], p1[1] - p0[1]];
    let mut range: Option<(f64, f64)> = None;
    let mut add = |low: f64, high: f64| {
        let (low, high) = (low.max(0.0), high.min(1.0));
        if low < high { range = Some(range.map_or((low, high), |old| (old.0.min(low), old.1.max(high)))); }
    };
    for center in [a, b] {
        let q = [p0[0] - center[0], p0[1] - center[1]];
        let (square, half, rest) = (d[0] * d[0] + d[1] * d[1], d[0] * q[0] + d[1] * q[1], q[0] * q[0] + q[1] * q[1] - radius * radius);
        let discriminant = half * half - square * rest;
        if square > 0.0 && discriminant > 0.0 { add((-half - discriminant.sqrt()) / square, (-half + discriminant.sqrt()) / square); }
    }
    let e = unit(a, b)?;
    let clip = |value: f64, rate: f64, min: f64, max: f64| -> Option<(f64, f64)> {
        if rate.abs() < 1e-15 { return (value > min && value < max).then_some((f64::NEG_INFINITY, f64::INFINITY)); }
        let (x, y) = ((min - value) / rate, (max - value) / rate);
        Some((x.min(y), x.max(y)))
    };
    let q = [p0[0] - a[0], p0[1] - a[1]];
    let along = clip(q[0] * e[0] + q[1] * e[1], d[0] * e[0] + d[1] * e[1], 0.0, span(a, b));
    let across = clip(q[1] * e[0] - q[0] * e[1], d[1] * e[0] - d[0] * e[1], -radius, radius);
    if let (Some(along), Some(across)) = (along, across) {
        let (low, high) = (along.0.max(across.0), along.1.min(across.1));
        if low < high { add(low, high); }
    }
    range
}

impl Track {
    fn keep(&mut self, edge: usize) {
        let (p0, p1, radius) = (self.raw[edge], self.raw[edge + 1], self.clearance[edge]);
        let mut blocked: Vec<(f64, f64)> = if radius > 0.0 { self.source.windows(2).filter_map(|pair| inside(p0, p1, pair[0], pair[1], radius)).collect() } else { Vec::new() };
        blocked.sort_by(|a, b| a.0.total_cmp(&b.0));
        blocked.push((1.0, 1.0));
        let mut from = 0.0;
        let mut reaches_end = false;
        for (low, high) in blocked {
            if low - from > 1e-12 {
                let (a, b) = (lerp(p0, p1, from), lerp(p0, p1, low));
                match self.runs.last_mut() {
                    Some(run) if self.reaches_end && from <= 1e-12 => run.push(b),
                    _ => self.runs.push(vec![a, b]),
                }
                reaches_end = low >= 1.0 - 1e-12;
            }
            from = from.max(high);
        }
        self.reaches_end = reaches_end;
    }
}

fn meet(a: Point, b: Point, c: Point, d: Point, slack: f64) -> Option<Point> {
    let (r, s) = ([b[0] - a[0], b[1] - a[1]], [d[0] - c[0], d[1] - c[1]]);
    let denominator = r[0] * s[1] - r[1] * s[0];
    let (long, short) = (span(a, b), span(c, d));
    if denominator.abs() <= 1e-12 * long * short { return (to_segment(c, a, b) <= slack).then_some(c); }
    let q = [c[0] - a[0], c[1] - a[1]];
    let (t, u) = ((q[0] * s[1] - q[1] * s[0]) / denominator, (q[0] * r[1] - q[1] * r[0]) / denominator);
    let within = |value: f64, length: f64| value >= -1e-9 - SAME / length && value <= 1.0 + 1e-9 + SAME / length;
    (within(t, long) && within(u, short)).then(|| lerp(a, b, t.clamp(0.0, 1.0)))
}

/// 🫂️ Whether cutting at `x` loses no shape: all that goes away is tiny or still lies along what stays.
fn harmless(out: &[Point], run: &[Point], i: usize, j: usize, x: Point, slack: f64) -> bool {
    let tail: Vec<Point> = std::iter::once(x).chain(out[i + 1..].iter().copied()).collect();
    let head: Vec<Point> = run[..=j].iter().copied().chain(std::iter::once(x)).collect();
    let length = |points: &[Point]| points.windows(2).map(|pair| span(pair[0], pair[1])).sum::<f64>();
    if length(&tail) + length(&head) <= 8.0 * slack { return true; }
    let kept: Vec<Point> = out[..=i].iter().copied().chain(std::iter::once(x)).chain(run[j + 1..].iter().copied()).collect();
    let covered = |p: Point| kept.windows(2).any(|pair| to_segment(p, pair[0], pair[1]) <= 4.0 * slack);
    [&tail, &head].into_iter().all(|removed| removed.windows(2).all(|pair| (0..=4).all(|step| covered(lerp(pair[0], pair[1], f64::from(step) / 4.0)))))
}

/// 🪢️ Joins a kept run to the output where they cross near the gap between them, which removes the loop.
fn stitch(pieces: &mut Vec<Vec<Point>>, run: Vec<Point>, limit: f64, slack: f64) {
    let Some(out) = pieces.last_mut() else { pieces.push(run); return };
    let mut best: Option<(f64, usize, usize, Point)> = None;
    let mut back = 0.0;
    for i in (0..out.len().saturating_sub(1)).rev() {
        if back > limit { break; }
        let mut forward = 0.0;
        for j in 0..run.len() - 1 {
            if forward > limit { break; }
            if let Some(x) = meet(out[i], out[i + 1], run[j], run[j + 1], slack) {
                let cost = back + span(x, out[i + 1]) + forward + span(run[j], x);
                if best.is_none_or(|(old, ..)| cost < old) && harmless(out, &run, i, j, x, slack) { best = Some((cost, i, j, x)); }
            }
            forward += span(run[j], run[j + 1]);
        }
        back += span(out[i], out[i + 1]);
    }
    if let Some((_, i, j, x)) = best {
        out.truncate(i + 1);
        out.push(x);
        out.extend_from_slice(&run[j + 1..]);
    } else if span(out[out.len() - 1], run[0]) <= slack * 4.0 {
        out.extend(run);
    } else {
        pieces.push(run);
    }
}

fn tidy(points: Vec<Point>) -> Vec<Point> {
    let mut output: Vec<Point> = Vec::with_capacity(points.len());
    for p in points {
        if output.last().is_some_and(|&last| span(last, p) <= SAME) { continue; }
        while output.len() > 1 {
            let (a, b) = (output[output.len() - 2], output[output.len() - 1]);
            let (Some(u), Some(v)) = (unit(a, b), unit(b, p)) else { break };
            if (u[0] * v[1] - u[1] * v[0]).abs() > 1e-9 || u[0] * v[0] + u[1] * v[1] < 0.0 { break; }
            output.pop();
        }
        output.push(p);
    }
    output
}

/// ⏱️ The offset as bounded turns over its raw edges, so a long one shows progress and can be abandoned.
#[derive(semio_framework_value::RetireOwned)]
pub struct ParallelJob {
    tracks: Vec<Track>,
    track: usize,
    edge: usize,
    done: usize,
    total: usize,
    limit: f64,
    slack: f64,
    least: f64,
}

impl ParallelJob {
    /// 🚀️ Closed subpaths are left out; a distance that is not a number gives an empty job.
    pub fn new(segments: &[PathSegment], distance: f64, join: StrokeJoin, tolerance: f64) -> Result<Self, &'static str> {
        if !segments.iter().all(semio_s_artifact_draw_drawing_model::valid_path_segment) { return Err("drawing.path.invalid-path-geometry"); }
        let mut tolerance = if tolerance > 0.0 && tolerance.is_finite() { tolerance } else { 0.02 };
        let size = distance.abs();
        if size > 0.0 { tolerance = tolerance.min(size / 8.0); }
        let slack = 2.0 * tolerance;
        let mut tracks = Vec::new();
        let mut points = 0;
        for contour in crate::contours::contours(segments)? {
            if contour.closed || !distance.is_finite() { continue; }
            let samples = sampled(contour.start, &contour.edges, distance, tolerance);
            if samples.is_empty() { continue; }
            let track = raw(&samples, distance, join, tolerance, slack);
            points += track.raw.len();
            if points > PARALLEL_POINT_CAPACITY { return Err("drawing.path.offset-capacity"); }
            tracks.push(track);
        }
        let total = tracks.iter().map(|track| track.clearance.len()).sum();
        Ok(Self { tracks, track: 0, edge: 0, done: 0, total, limit: 4.0 * size + 4.0 * slack, slack, least: if size > 0.0 { 4.0 * slack } else { 0.0 } })
    }

    /// ▶️ Trims up to `edges` raw edges; `true` once all are done.
    pub fn advance(&mut self, edges: usize) -> bool {
        let mut budget = edges;
        while budget > 0 {
            let Some(track) = self.tracks.get_mut(self.track) else { break };
            if self.edge >= track.clearance.len() { self.track += 1; self.edge = 0; continue; }
            track.keep(self.edge);
            self.edge += 1;
            self.done += 1;
            budget -= 1;
        }
        self.done == self.total
    }

    pub fn progress(&self) -> (usize, usize) { (self.done, self.total) }

    /// 📤️ One open subpath per connected piece that survived; slivers where the offset only grazes are dropped.
    pub fn finish(self) -> Vec<PathSegment> {
        let (limit, slack, least) = (self.limit, self.slack, self.least);
        self.tracks.into_iter().flat_map(|track| {
            let mut pieces = Vec::new();
            for run in track.runs { stitch(&mut pieces, run, limit, slack); }
            pieces
        }).map(tidy).filter(|piece| piece.len() > 1 && piece.windows(2).map(|pair| span(pair[0], pair[1])).sum::<f64>() > least).flat_map(|piece| {
            piece.into_iter().enumerate().map(|(index, to)| if index == 0 { PathSegment::Move { to } } else { PathSegment::Line { to } })
        }).collect()
    }
}

/// ↔️ The whole offset at once; [`ParallelJob`] is the interruptible form.
pub fn parallel(segments: &[PathSegment], distance: f64, join: StrokeJoin, tolerance: f64) -> Result<Vec<PathSegment>, &'static str> {
    let mut job = ParallelJob::new(segments, distance, join, tolerance)?;
    while !job.advance(64) {}
    Ok(job.finish())
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
