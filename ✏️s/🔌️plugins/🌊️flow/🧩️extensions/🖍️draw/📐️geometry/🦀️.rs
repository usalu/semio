//! 📐️ Pure planar geometry of the draw operators: segment builders, flattening, measurement and path editing.
//! @see https://www.w3.org/TR/SVG11/implnote.html#ArcImplementationNotes

use flow_extension_sdk::{Affine2D, DrawingNode, DrawingScene, FillRule};
use semio_framework_2d::{PathSegment, Vec2};
use std::f64::consts::{FRAC_PI_2, TAU};

/// 📏️ Most points one flattened drawing may hold, bounding the work of every measuring operator.
pub const MAX_POINTS: usize = 20_000;
/// ✳️ Most points of a contour that is tested for crossing edges one pair at a time.
const CROSSING_LIMIT: usize = 1_000;
/// ⭕️ Cubic control distance of a quarter circle, equal to the drawing kernel's.
const QUARTER: f64 = 0.552_284_749_8;

/// ➕️ Sum of two vectors.
pub fn add(a: Vec2, b: Vec2) -> Vec2 {
    [a[0] + b[0], a[1] + b[1]]
}

/// ➖️ Difference of two vectors.
pub fn sub(a: Vec2, b: Vec2) -> Vec2 {
    [a[0] - b[0], a[1] - b[1]]
}

/// ✖️ Vector times a factor.
pub fn times(a: Vec2, factor: f64) -> Vec2 {
    [a[0] * factor, a[1] * factor]
}

/// 📏️ Distance between two points.
pub fn distance(a: Vec2, b: Vec2) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// 🧭️ Point at an angle and radius around a center.
pub fn polar(center: Vec2, radius: f64, angle: f64) -> Vec2 {
    [center[0] + radius * angle.cos(), center[1] + radius * angle.sin()]
}

/// 🔺️ Straight contour through points, closed on demand.
pub fn polyline(points: &[Vec2], closed: bool) -> Vec<PathSegment> {
    let mut segments: Vec<PathSegment> = points.iter().enumerate().map(|(index, &to)| if index == 0 { PathSegment::Move { to } } else { PathSegment::Line { to } }).collect();
    if closed && !segments.is_empty() {
        segments.push(PathSegment::Close);
    }
    segments
}

/// 🌙️ Cubic segments of a circular arc, continuing from its start point.
pub fn arc_cubics(center: Vec2, radius: f64, start: f64, sweep: f64) -> Vec<PathSegment> {
    let pieces = (sweep.abs() / FRAC_PI_2 - 1e-9).ceil().max(1.0).min(64.0);
    let step = sweep / pieces;
    let k = 4.0 / 3.0 * (step / 4.0).tan() * radius;
    (0..pieces as usize)
        .map(|index| {
            let a = start + step * index as f64;
            let b = a + step;
            let (from, to) = (polar(center, radius, a), polar(center, radius, b));
            PathSegment::Cubic { ctrl1: [from[0] - k * a.sin(), from[1] + k * a.cos()], ctrl2: [to[0] + k * b.sin(), to[1] - k * b.cos()], to }
        })
        .collect()
}

/// ⚪️ Closed circle contour; a negative `sweep` sign winds it the other way.
pub fn circle(center: Vec2, radius: f64, sweep: f64) -> Vec<PathSegment> {
    let mut segments = vec![PathSegment::Move { to: polar(center, radius, -FRAC_PI_2) }];
    segments.extend(arc_cubics(center, radius, -FRAC_PI_2, TAU.copysign(sweep)));
    segments.push(PathSegment::Close);
    segments
}

/// ⬭️ Closed ellipse contour with the kernel's four cubic quarters.
fn ellipse(cx: f64, cy: f64, rx: f64, ry: f64) -> Vec<PathSegment> {
    let (ox, oy) = (rx * QUARTER, ry * QUARTER);
    vec![
        PathSegment::Move { to: [cx, cy - ry] },
        PathSegment::Cubic { ctrl1: [cx + ox, cy - ry], ctrl2: [cx + rx, cy - oy], to: [cx + rx, cy] },
        PathSegment::Cubic { ctrl1: [cx + rx, cy + oy], ctrl2: [cx + ox, cy + ry], to: [cx, cy + ry] },
        PathSegment::Cubic { ctrl1: [cx - ox, cy + ry], ctrl2: [cx - rx, cy + oy], to: [cx - rx, cy] },
        PathSegment::Cubic { ctrl1: [cx - rx, cy - oy], ctrl2: [cx - ox, cy - ry], to: [cx, cy - ry] },
        PathSegment::Close,
    ]
}

/// ▢️ Rectangle with circular corners; the radius is limited to half the shorter side.
pub fn rounded_rect(x: f64, y: f64, width: f64, height: f64, radius: f64) -> Vec<PathSegment> {
    let r = radius.min(width / 2.0).min(height / 2.0);
    if r <= 0.0 {
        return polyline(&[[x, y], [x + width, y], [x + width, y + height], [x, y + height]], true);
    }
    let mut segments = vec![PathSegment::Move { to: [x + r, y] }];
    for (to, center, start) in [
        ([x + width - r, y], [x + width - r, y + r], -FRAC_PI_2),
        ([x + width, y + height - r], [x + width - r, y + height - r], 0.0),
        ([x + r, y + height], [x + r, y + height - r], FRAC_PI_2),
        ([x, y + r], [x + r, y + r], 2.0 * FRAC_PI_2),
    ] {
        segments.push(PathSegment::Line { to });
        segments.extend(arc_cubics(center, r, start, FRAC_PI_2));
    }
    segments.push(PathSegment::Close);
    segments
}

/// 🌓️ Circular arc from one point to another that turns by `sweep` radians, less than a full circle; straight when there is no turn or no chord.
pub fn arc_to(from: Vec2, to: Vec2, sweep: f64) -> Vec<PathSegment> {
    let chord = distance(from, to);
    if chord == 0.0 || sweep.abs() < 1e-9 {
        return vec![PathSegment::Line { to }];
    }
    let along = times(sub(to, from), 1.0 / chord);
    let center = add(times(add(from, to), 0.5), times([-along[1], along[0]], chord / 2.0 / (sweep / 2.0).tan()));
    let mut segments = arc_cubics(center, distance(from, center), (from[1] - center[1]).atan2(from[0] - center[0]), sweep);
    if let Some(PathSegment::Cubic { to: last, .. }) = segments.last_mut() {
        *last = to;
    }
    segments
}

/// 🌈️ Smooth contour through every point (uniform Catmull-Rom as cubics).
/// @see https://en.wikipedia.org/wiki/Cubic_Hermite_spline#Catmull%E2%80%93Rom_spline
pub fn spline(points: &[Vec2], closed: bool) -> Vec<PathSegment> {
    let count = points.len();
    if count < 3 {
        return polyline(points, false);
    }
    let at = |index: isize| if closed { points[index.rem_euclid(count as isize) as usize] } else { points[index.clamp(0, count as isize - 1) as usize] };
    let mut segments = vec![PathSegment::Move { to: points[0] }];
    let spans = if closed { count } else { count - 1 };
    for span in 0..spans as isize {
        let (p0, p1, p2, p3) = (at(span - 1), at(span), at(span + 1), at(span + 2));
        let ctrl1 = if !closed && span == 0 { p1 } else { add(p1, times(sub(p2, p0), 1.0 / 6.0)) };
        let ctrl2 = if !closed && span == spans as isize - 1 { p2 } else { sub(p2, times(sub(p3, p1), 1.0 / 6.0)) };
        segments.push(PathSegment::Cubic { ctrl1, ctrl2, to: p2 });
    }
    if closed {
        segments.push(PathSegment::Close);
    }
    segments
}

/// 🌀️ SVG elliptical arc as cubics, by the endpoint-to-center conversion of the specification.
pub fn svg_arc(from: Vec2, radii: Vec2, rotation_degrees: f64, large: bool, sweep: bool, to: Vec2) -> Vec<PathSegment> {
    let (mut rx, mut ry) = (radii[0].abs(), radii[1].abs());
    if from == to {
        return Vec::new();
    }
    if rx == 0.0 || ry == 0.0 {
        return vec![PathSegment::Line { to }];
    }
    let (sin, cos) = rotation_degrees.to_radians().sin_cos();
    let half = times(sub(from, to), 0.5);
    let p = [cos * half[0] + sin * half[1], -sin * half[0] + cos * half[1]];
    let lambda = (p[0] / rx).powi(2) + (p[1] / ry).powi(2);
    if lambda > 1.0 {
        rx *= lambda.sqrt();
        ry *= lambda.sqrt();
    }
    let denominator = (rx * p[1]).powi(2) + (ry * p[0]).powi(2);
    let factor = (((rx * ry).powi(2) - denominator).max(0.0) / denominator).sqrt() * if large == sweep { -1.0 } else { 1.0 };
    let c = [factor * rx * p[1] / ry, -factor * ry * p[0] / rx];
    let middle = times(add(from, to), 0.5);
    let center = [cos * c[0] - sin * c[1] + middle[0], sin * c[0] + cos * c[1] + middle[1]];
    let start = ((p[1] - c[1]) / ry).atan2((p[0] - c[0]) / rx);
    let end = ((-p[1] - c[1]) / ry).atan2((-p[0] - c[0]) / rx);
    let mut angle = (end - start).rem_euclid(TAU);
    if !sweep {
        angle -= TAU;
    }
    let matrix = Affine2D([cos * rx, sin * rx, -sin * ry, cos * ry, center[0], center[1]]);
    let mut segments = transform(&arc_cubics([0.0, 0.0], 1.0, start, angle), matrix);
    if let Some(PathSegment::Cubic { to: last, .. }) = segments.last_mut() {
        *last = to;
    }
    segments
}

/// 🔄️ Applies an affine transform to every point; elliptical arcs are turned into cubics first, which transform exactly.
pub fn transform(segments: &[PathSegment], matrix: Affine2D) -> Vec<PathSegment> {
    let at = |point: Vec2| matrix.transform_point(point);
    let expanded;
    let plain = if segments.iter().any(|segment| matches!(segment, PathSegment::Arc { .. })) {
        expanded = segments_of(&contours(segments));
        &expanded[..]
    } else {
        segments
    };
    plain
        .iter()
        .map(|segment| match *segment {
            PathSegment::Move { to } => PathSegment::Move { to: at(to) },
            PathSegment::Line { to } => PathSegment::Line { to: at(to) },
            PathSegment::Quad { ctrl, to } => PathSegment::Quad { ctrl: at(ctrl), to: at(to) },
            PathSegment::Cubic { ctrl1, ctrl2, to } => PathSegment::Cubic { ctrl1: at(ctrl1), ctrl2: at(ctrl2), to: at(to) },
            PathSegment::Close | PathSegment::Arc { .. } => segment.clone(),
        })
        .collect()
}

/// 🧵️ One connected run of segments.
pub struct Contour {
    pub start: Vec2,
    pub body: Vec<PathSegment>,
    pub closed: bool,
}

fn end_of(segment: &PathSegment) -> Option<Vec2> {
    match *segment {
        PathSegment::Move { to } | PathSegment::Line { to } | PathSegment::Quad { to, .. } | PathSegment::Cubic { to, .. } | PathSegment::Arc { to, .. } => Some(to),
        PathSegment::Close => None,
    }
}

impl Contour {
    /// 🖊️ Where the next appended segment starts.
    pub fn pen(&self) -> Vec2 {
        if self.closed { self.start } else { self.body.last().and_then(end_of).unwrap_or(self.start) }
    }

    /// 🚩️ Whether the contour only marks the start of a path still to be drawn.
    pub fn is_anchor(&self) -> bool {
        !self.closed && matches!(self.body.as_slice(), [PathSegment::Line { to }] if *to == self.start)
    }
}

/// ✂️ Splits segments into contours and turns every elliptical arc into cubics.
pub fn contours(segments: &[PathSegment]) -> Vec<Contour> {
    let mut all: Vec<Contour> = Vec::new();
    let (mut pen, mut start, mut open) = ([0.0, 0.0], [0.0, 0.0], false);
    for segment in segments {
        match *segment {
            PathSegment::Move { to } => {
                (pen, start, open) = (to, to, false);
            }
            PathSegment::Close => {
                if open {
                    if let Some(contour) = all.last_mut() {
                        contour.closed = true;
                    }
                }
                (pen, open) = (start, false);
            }
            _ => {
                if !open {
                    all.push(Contour { start: pen, body: Vec::new(), closed: false });
                    open = true;
                }
                if let Some(contour) = all.last_mut() {
                    match *segment {
                        PathSegment::Arc { rx, ry, rotation, large_arc, sweep, to } => contour.body.extend(svg_arc(pen, [rx, ry], rotation, large_arc, sweep, to)),
                        _ => contour.body.push(segment.clone()),
                    }
                }
                pen = end_of(segment).unwrap_or(pen);
            }
        }
    }
    all
}

/// 🔗️ Segments of contours, the inverse of [`contours`].
pub fn segments_of(all: &[Contour]) -> Vec<PathSegment> {
    all.iter()
        .flat_map(|contour| std::iter::once(PathSegment::Move { to: contour.start }).chain(contour.body.iter().cloned()).chain(contour.closed.then_some(PathSegment::Close)))
        .collect()
}

/// ↩️ The same contour travelled backwards.
pub fn reversed(contour: &Contour) -> Contour {
    let mut froms = Vec::with_capacity(contour.body.len());
    let mut pen = contour.start;
    for segment in &contour.body {
        froms.push(pen);
        pen = end_of(segment).unwrap_or(pen);
    }
    let body = contour
        .body
        .iter()
        .zip(froms)
        .rev()
        .map(|(segment, to)| match *segment {
            PathSegment::Quad { ctrl, .. } => PathSegment::Quad { ctrl, to },
            PathSegment::Cubic { ctrl1, ctrl2, .. } => PathSegment::Cubic { ctrl1: ctrl2, ctrl2: ctrl1, to },
            _ => PathSegment::Line { to },
        })
        .collect();
    Contour { start: pen, body, closed: contour.closed }
}

/// 〰️ A flattened contour; a closed one does not repeat its first point.
#[derive(Clone)]
pub struct Flat {
    pub points: Vec<Vec2>,
    pub closed: bool,
}

impl Flat {
    /// 🔗️ The point sequence with the closing edge made explicit.
    pub fn walk(&self) -> impl Iterator<Item = (Vec2, Vec2)> + '_ {
        let count = self.points.len();
        let edges = if self.closed && count > 1 { count } else { count.saturating_sub(1) };
        (0..edges).map(move |index| (self.points[index], self.points[(index + 1) % count]))
    }
}

fn cubic_into(points: &mut Vec<Vec2>, from: Vec2, ctrl1: Vec2, ctrl2: Vec2, to: Vec2, tolerance: f64) {
    let deviation = |ctrl: Vec2, third: Vec2| distance(ctrl, third);
    let flatness = deviation(ctrl1, add(from, times(sub(to, from), 1.0 / 3.0))).max(deviation(ctrl2, add(from, times(sub(to, from), 2.0 / 3.0))));
    let pieces = (flatness / tolerance).sqrt().ceil().clamp(1.0, 256.0) as usize;
    for index in 1..=pieces {
        let t = index as f64 / pieces as f64;
        let u = 1.0 - t;
        let at = |axis: usize| u * u * u * from[axis] + 3.0 * u * u * t * ctrl1[axis] + 3.0 * u * t * t * ctrl2[axis] + t * t * t * to[axis];
        points.push([at(0), at(1)]);
    }
}

/// 📏️ Flattens segments into polylines, refusing more than [`MAX_POINTS`] points.
pub fn flatten(segments: &[PathSegment]) -> Option<Vec<Flat>> {
    let extent = segments.iter().filter_map(end_of).fold(1.0f64, |extent, point| extent.max(point[0].abs()).max(point[1].abs()));
    let tolerance = extent * 1e-5;
    let mut total = 0;
    let mut flats = Vec::new();
    for contour in contours(segments) {
        let mut points = vec![contour.start];
        let mut pen = contour.start;
        for segment in &contour.body {
            match *segment {
                PathSegment::Quad { ctrl, to } => cubic_into(&mut points, pen, add(pen, times(sub(ctrl, pen), 2.0 / 3.0)), add(to, times(sub(ctrl, to), 2.0 / 3.0)), to, tolerance),
                PathSegment::Cubic { ctrl1, ctrl2, to } => cubic_into(&mut points, pen, ctrl1, ctrl2, to, tolerance),
                _ => points.extend(end_of(segment)),
            }
            pen = end_of(segment).unwrap_or(pen);
            if total + points.len() > MAX_POINTS {
                return None;
            }
        }
        points.dedup_by(|a, b| distance(*a, *b) <= tolerance * 1e-3);
        if contour.closed && points.len() > 1 && distance(points[0], points[points.len() - 1]) <= tolerance * 1e-3 {
            points.pop();
        }
        total += points.len();
        flats.push(Flat { points, closed: contour.closed });
    }
    Some(flats)
}

/// 🟦️ One leaf of a flattened drawing in world coordinates.
pub struct Leaf {
    pub segments: Vec<PathSegment>,
    pub text: bool,
    pub rule: FillRule,
}

/// 🔤️ Box of a text node around its baseline origin, from the font-independent fallback extent.
pub fn text_box(x: f64, y: f64, content: &str, size: f64) -> [f64; 4] {
    let [width, height] = semio_framework_2d::text::drawing_text_fallback_extent(content, size);
    [x, y - size * 0.8, width, height]
}

/// 🍃️ World-space segments of every node of a scene; a text contributes the outline of its box.
pub fn leaves(scene: &DrawingScene) -> Vec<Leaf> {
    scene
        .nodes
        .iter()
        .map(|node| {
            let (local, text) = match &node.node {
                DrawingNode::Rect { x, y, width, height } => (polyline(&[[*x, *y], [x + width, *y], [x + width, y + height], [*x, y + height]], true), false),
                DrawingNode::Ellipse { cx, cy, rx, ry } => (ellipse(*cx, *cy, *rx, *ry), false),
                DrawingNode::Circle { cx, cy, r } => (ellipse(*cx, *cy, *r, *r), false),
                DrawingNode::Line { x1, y1, x2, y2 } => (polyline(&[[*x1, *y1], [*x2, *y2]], false), false),
                DrawingNode::Polygon { points } => (polyline(points, true), false),
                DrawingNode::Path { segments } => (segments_of(&contours(segments)), false),
                DrawingNode::Text { x, y, content, size, .. } => {
                    let [left, top, width, height] = text_box(*x, *y, content, *size);
                    (polyline(&[[left, top], [left + width, top], [left + width, top + height], [left, top + height]], true), true)
                }
                DrawingNode::Group { .. } => (Vec::new(), false),
            };
            Leaf { segments: transform(&local, node.transform), text, rule: node.fill_rule.unwrap_or_default() }
        })
        .collect()
}

/// 📦️ Smallest axis-aligned box `[x, y, width, height]` around flattened contours.
pub fn bounds(flats: &[Flat]) -> Option<[f64; 4]> {
    let mut points = flats.iter().flat_map(|flat| flat.points.iter());
    let first = *points.next()?;
    let (low, high) = points.fold((first, first), |(low, high), point| ([low[0].min(point[0]), low[1].min(point[1])], [high[0].max(point[0]), high[1].max(point[1])]));
    Some([low[0], low[1], high[0] - low[0], high[1] - low[1]])
}

/// 📏️ Total length of flattened contours.
pub fn length(flats: &[Flat]) -> f64 {
    flats.iter().flat_map(Flat::walk).map(|(a, b)| distance(a, b)).sum()
}

/// 🔁️ Signed shoelace area of one contour.
pub fn signed_area(points: &[Vec2]) -> f64 {
    let count = points.len();
    (0..count).map(|index| points[index][0] * points[(index + 1) % count][1] - points[(index + 1) % count][0] * points[index][1]).sum::<f64>() / 2.0
}

/// ⬛️ Area enclosed by one shape; oppositely wound contours cut holes.
pub fn area(flats: &[Flat]) -> f64 {
    flats.iter().filter(|flat| flat.closed).map(|flat| signed_area(&flat.points)).sum::<f64>().abs()
}

/// ✳️ Whether two edges of a contour cross each other; contours beyond [`CROSSING_LIMIT`] points count as crossing.
pub fn crosses_itself(flat: &Flat) -> bool {
    if flat.points.len() > CROSSING_LIMIT {
        return true;
    }
    let edges: Vec<(Vec2, Vec2)> = flat.walk().collect();
    let side = |a: Vec2, b: Vec2, p: Vec2| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    edges.iter().enumerate().any(|(index, &(a, b))| edges[index + 1..].iter().any(|&(c, d)| side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0))
}

/// 🎯️ Whether a point lies inside, by the shape's fill rule, or on the boundary of its closed contours.
pub fn contains(flats: &[Flat], point: Vec2, rule: FillRule) -> bool {
    let mut winding = 0i32;
    for flat in flats.iter().filter(|flat| flat.closed) {
        for (a, b) in flat.walk() {
            let cross = (b[0] - a[0]) * (point[1] - a[1]) - (point[0] - a[0]) * (b[1] - a[1]);
            if cross.abs() <= 1e-9 * distance(a, b) && distance(a, point) + distance(point, b) <= distance(a, b) * (1.0 + 1e-9) {
                return true;
            }
            if a[1] <= point[1] && b[1] > point[1] && cross > 0.0 {
                winding += 1;
            } else if a[1] > point[1] && b[1] <= point[1] && cross < 0.0 {
                winding -= 1;
            }
        }
    }
    match rule {
        FillRule::Nonzero => winding != 0,
        FillRule::Evenodd => winding % 2 != 0,
    }
}

/// 📍️ Points and unit tangents at ascending distances along flattened contours, in one walk; distances past the end give the last point.
pub fn samples(flats: &[Flat], stations: &[f64]) -> Vec<(Vec2, Vec2)> {
    let edges: Vec<(Vec2, Vec2, f64)> = flats.iter().flat_map(Flat::walk).map(|(a, b)| (a, b, distance(a, b))).filter(|edge| edge.2 > 0.0).collect();
    let (mut index, mut passed) = (0, 0.0);
    let mut samples = Vec::with_capacity(stations.len());
    for &station in stations {
        while index + 1 < edges.len() && station - passed > edges[index].2 {
            passed += edges[index].2;
            index += 1;
        }
        let Some(&(a, b, edge)) = edges.get(index) else { break };
        let tangent = times(sub(b, a), 1.0 / edge);
        samples.push((add(a, times(tangent, (station - passed).clamp(0.0, edge))), tangent));
    }
    samples
}

/// 📍️ Point and unit tangent at a distance along flattened contours.
pub fn sample(flats: &[Flat], at: f64) -> Option<(Vec2, Vec2)> {
    samples(flats, &[at]).pop()
}

/// 🪄️ Parallel contour with mitred corners (bevelled beyond a ratio of four); positive grows a closed contour.
/// Returns `None` when an edge would turn around, which means the offset collapses the contour.
pub fn offset(flat: &Flat, by: f64) -> Option<Flat> {
    let edges: Vec<(Vec2, Vec2)> = flat.walk().filter(|(a, b)| distance(*a, *b) > 0.0).collect();
    if edges.is_empty() {
        return None;
    }
    let signed = if flat.closed && signed_area(&flat.points) < 0.0 { -by } else { by };
    let normal = |(a, b): (Vec2, Vec2)| {
        let d = times(sub(b, a), 1.0 / distance(a, b));
        [d[1], -d[0]]
    };
    let count = edges.len();
    let vertices = if flat.closed { count } else { count + 1 };
    let mut corners: Vec<Vec<Vec2>> = Vec::with_capacity(vertices);
    for index in 0..vertices {
        let before = if index > 0 { Some(edges[index - 1]) } else { flat.closed.then(|| edges[count - 1]) };
        let after = if index < count { Some(edges[index]) } else { None };
        let corner = match (before, after) {
            (Some(before), Some(after)) => {
                let (m, n) = (normal(before), normal(after));
                let bend = 1.0 + m[0] * n[0] + m[1] * n[1];
                if bend >= 0.125 { vec![add(after.0, times(add(m, n), signed / bend))] } else { vec![add(after.0, times(m, signed)), add(after.0, times(n, signed))] }
            }
            (None, Some(after)) => vec![add(after.0, times(normal(after), signed))],
            (Some(before), None) => vec![add(before.1, times(normal(before), signed))],
            (None, None) => Vec::new(),
        };
        corners.push(corner);
    }
    for (index, &(a, b)) in edges.iter().enumerate() {
        let from = *corners[index].last()?;
        let to = *corners[(index + 1) % vertices].first()?;
        let (old, new) = (sub(b, a), sub(to, from));
        if old[0] * new[0] + old[1] * new[1] < 0.0 {
            return None;
        }
    }
    Some(Flat { points: corners.concat(), closed: flat.closed })
}

fn distance_to_segment(point: Vec2, a: Vec2, b: Vec2) -> f64 {
    let ab = sub(b, a);
    let squared = ab[0] * ab[0] + ab[1] * ab[1];
    let t = if squared == 0.0 { 0.0 } else { (((point[0] - a[0]) * ab[0] + (point[1] - a[1]) * ab[1]) / squared).clamp(0.0, 1.0) };
    distance(point, add(a, times(ab, t)))
}

/// 🪶️ Ramer-Douglas-Peucker: drops points closer than `tolerance` to the remaining outline.
/// @see https://en.wikipedia.org/wiki/Ramer%E2%80%93Douglas%E2%80%93Peucker_algorithm
pub fn simplify(flat: &Flat, tolerance: f64) -> Flat {
    let mut points = flat.points.clone();
    if points.len() < 3 {
        return flat.clone();
    }
    if flat.closed {
        points.push(points[0]);
    }
    let last = points.len() - 1;
    let mut keep = vec![false; points.len()];
    keep[0] = true;
    keep[last] = true;
    let mut stack = vec![(0, last)];
    if flat.closed {
        let far = (1..last).max_by(|&a, &b| distance(points[0], points[a]).total_cmp(&distance(points[0], points[b]))).unwrap_or(1);
        keep[far] = true;
        stack = vec![(0, far), (far, last)];
    }
    while let Some((from, to)) = stack.pop() {
        let worst = (from + 1..to).map(|index| (index, distance_to_segment(points[index], points[from], points[to]))).max_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((index, deviation)) = worst {
            if deviation > tolerance {
                keep[index] = true;
                stack.push((from, index));
                stack.push((index, to));
            }
        }
    }
    let mut kept: Vec<Vec2> = points.iter().zip(keep).filter_map(|(point, keep)| keep.then_some(*point)).collect();
    if flat.closed {
        kept.pop();
    }
    Flat { points: kept, closed: flat.closed }
}

/// 📜️ Parses SVG path data (all commands, absolute and relative) into arc-free segments.
/// @see https://www.w3.org/TR/SVG11/paths.html#PathData
pub fn parse_svg_path(data: &str) -> Result<Vec<PathSegment>, String> {
    let bytes = data.as_bytes();
    let mut at = 0;
    let skip = |at: &mut usize| {
        while *at < bytes.len() && (bytes[*at].is_ascii_whitespace() || bytes[*at] == b',') {
            *at += 1;
        }
    };
    let number = |at: &mut usize| -> Result<f64, String> {
        skip(at);
        let start = *at;
        if matches!(bytes.get(*at), Some(b'+' | b'-')) {
            *at += 1;
        }
        let mut dot = false;
        while let Some(&byte) = bytes.get(*at) {
            if byte == b'.' && !dot {
                dot = true;
            } else if !byte.is_ascii_digit() {
                break;
            }
            *at += 1;
        }
        if matches!(bytes.get(*at), Some(b'e' | b'E')) {
            *at += 1;
            if matches!(bytes.get(*at), Some(b'+' | b'-')) {
                *at += 1;
            }
            while bytes.get(*at).is_some_and(u8::is_ascii_digit) {
                *at += 1;
            }
        }
        data[start..*at].parse::<f64>().ok().filter(|value| value.is_finite()).ok_or_else(|| format!("path data expects a number at position {start} / Pfaddaten erwarten eine Zahl an Position {start}"))
    };
    let flag = |at: &mut usize| -> Result<bool, String> {
        skip(at);
        let value = match bytes.get(*at) {
            Some(b'0') => false,
            Some(b'1') => true,
            _ => return Err(format!("path data expects a flag at position {at} / Pfaddaten erwarten ein Flag an Position {at}")),
        };
        *at += 1;
        Ok(value)
    };
    let mut segments = Vec::new();
    let (mut pen, mut start): (Vec2, Vec2) = ([0.0, 0.0], [0.0, 0.0]);
    let (mut command, mut cubic, mut quad): (u8, Option<Vec2>, Option<Vec2>) = (0, None, None);
    loop {
        skip(&mut at);
        let Some(&byte) = bytes.get(at) else { break };
        if byte.is_ascii_alphabetic() {
            command = byte;
            at += 1;
        } else if command == 0 || command.eq_ignore_ascii_case(&b'z') {
            return Err(format!("path data expects a command at position {at} / Pfaddaten erwarten einen Befehl an Position {at}"));
        }
        if segments.is_empty() && !command.eq_ignore_ascii_case(&b'm') {
            return Err("path data must start with a move command / Pfaddaten müssen mit einem Move-Befehl beginnen".into());
        }
        let base = if command.is_ascii_lowercase() { pen } else { [0.0, 0.0] };
        let point = |at: &mut usize| -> Result<Vec2, String> {
            let x = number(at)?;
            let y = number(at)?;
            Ok(add(base, [x, y]))
        };
        let (mut next_cubic, mut next_quad) = (None, None);
        match command.to_ascii_uppercase() {
            b'M' => {
                pen = point(&mut at)?;
                start = pen;
                segments.push(PathSegment::Move { to: pen });
                command = if command == b'm' { b'l' } else { b'L' };
            }
            b'L' => {
                pen = point(&mut at)?;
                segments.push(PathSegment::Line { to: pen });
            }
            b'H' => {
                pen = [base[0] + number(&mut at)?, pen[1]];
                segments.push(PathSegment::Line { to: pen });
            }
            b'V' => {
                pen = [pen[0], base[1] + number(&mut at)?];
                segments.push(PathSegment::Line { to: pen });
            }
            b'C' | b'S' => {
                let ctrl1 = if command.eq_ignore_ascii_case(&b'c') { point(&mut at)? } else { cubic.map_or(pen, |last| sub(times(pen, 2.0), last)) };
                let ctrl2 = point(&mut at)?;
                pen = point(&mut at)?;
                next_cubic = Some(ctrl2);
                segments.push(PathSegment::Cubic { ctrl1, ctrl2, to: pen });
            }
            b'Q' | b'T' => {
                let ctrl = if command.eq_ignore_ascii_case(&b'q') { point(&mut at)? } else { quad.map_or(pen, |last| sub(times(pen, 2.0), last)) };
                pen = point(&mut at)?;
                next_quad = Some(ctrl);
                segments.push(PathSegment::Quad { ctrl, to: pen });
            }
            b'A' => {
                let radii = [number(&mut at)?, number(&mut at)?];
                let rotation = number(&mut at)?;
                let (large, sweep) = (flag(&mut at)?, flag(&mut at)?);
                let to = point(&mut at)?;
                segments.extend(svg_arc(pen, radii, rotation, large, sweep, to));
                pen = to;
            }
            b'Z' => {
                segments.push(PathSegment::Close);
                pen = start;
            }
            other => return Err(format!("unknown path command {} / unbekannter Pfadbefehl {}", other as char, other as char)),
        }
        (cubic, quad) = (next_cubic, next_quad);
        if segments.len() > MAX_POINTS {
            return Err("path data is too long / Pfaddaten sind zu lang".into());
        }
    }
    Ok(segments)
}
