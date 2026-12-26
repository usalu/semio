//! 📏️ The plane outline of the curve entities as line and arc pieces in world coordinates: for previews, hatch boundaries,
//! tangent circles and arc segments. [Bulge](https://en.wikipedia.org/wiki/Arc_(geometry))

use semio_s_artifact_stdio_dwg_edits::geometry::{distance, nearest, Piece, Point};
use semio_s_artifact_stdio_dwg_edits::DwgEditVertex;
use semio_s_artifact_stdio_dwg_scene::DwgSegment;
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgEntityBody;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

const ELLIPSE_STEPS: u32 = 64;

/// 〰️ One curve entity: its pieces and whether they close.
#[derive(Clone, Debug, PartialEq)]
pub struct DwgOutline {
    pub pieces: Vec<Piece>,
    pub closed: bool,
}

fn pair(values: &[f64]) -> Point {
    [values.first().copied().unwrap_or_default(), values.get(1).copied().unwrap_or_default()]
}

fn sign(extrusion: &[f64]) -> f64 {
    if extrusion.get(2).is_some_and(|z| *z < 0.0) { -1.0 } else { 1.0 }
}

fn arcs(center: Point, radius: f64, start: f64, sweep: f64) -> Vec<Piece> {
    let count = if sweep.abs() > PI { 2 } else { 1 };
    (0..count).map(|index| Piece::arc(center, radius, start + sweep * f64::from(index) / f64::from(count), sweep / f64::from(count))).collect()
}

/// 🔍️ The outline of a line, circle, arc, ellipse or lightweight polyline; `None` for every other entity.
pub fn outline(body: &DwgEntityBody) -> Option<DwgOutline> {
    let (pieces, closed) = match body {
        DwgEntityBody::Line(line) => (vec![Piece::line(pair(&line.start), pair(&line.end))], false),
        DwgEntityBody::Circle(circle) => {
            let [x, y] = pair(&circle.center);
            (arcs([x * sign(&circle.extrusion), y], circle.radius, 0.0, TAU), true)
        }
        DwgEntityBody::Arc(arc) => {
            let [x, y] = pair(&arc.center);
            let turned = sign(&arc.extrusion);
            let start = if turned < 0.0 { PI - arc.end_angle } else { arc.start_angle };
            (arcs([x * turned, y], arc.radius, start, semio_s_artifact_stdio_dwg_edits::geometry::sweep(arc.start_angle, arc.end_angle)), false)
        }
        DwgEntityBody::Ellipse(ellipse) => {
            let (center, major, turned) = (pair(&ellipse.center), pair(&ellipse.major_axis), sign(&ellipse.extrusion));
            let minor = [-major[1] * ellipse.axis_ratio * turned, major[0] * ellipse.axis_ratio * turned];
            let end = if ellipse.end_parameter <= ellipse.start_parameter { ellipse.end_parameter + TAU } else { ellipse.end_parameter };
            let at = |step: u32| {
                let (sin, cos) = (ellipse.start_parameter + (end - ellipse.start_parameter) * f64::from(step) / f64::from(ELLIPSE_STEPS)).sin_cos();
                [center[0] + major[0] * cos + minor[0] * sin, center[1] + major[1] * cos + minor[1] * sin]
            };
            ((0..ELLIPSE_STEPS).map(|step| Piece::line(at(step), at(step + 1))).collect(), end - ellipse.start_parameter >= TAU - 1e-9)
        }
        DwgEntityBody::LwPolyline(polyline) => {
            let turned = sign(&polyline.extrusion);
            let count = polyline.vertices.len();
            let point = |index: usize| {
                let [x, y] = pair(&polyline.vertices[index % count].point);
                [x * turned, y]
            };
            let segments = if polyline.closed { count } else { count.saturating_sub(1) };
            ((0..segments).map(|index| Piece { a: point(index), b: point(index + 1), bulge: polyline.vertices[index].bulge * turned, width: [polyline.vertices[index].start_width.unwrap_or_default(), polyline.vertices[index].end_width.unwrap_or_default()] }).collect(), polyline.closed)
        }
        _ => return None,
    };
    (!pieces.is_empty()).then_some(DwgOutline { pieces, closed })
}

impl DwgOutline {
    /// 🖊️ The outline as canvas path segments.
    pub fn segments(&self) -> Vec<DwgSegment> {
        segments(&self.pieces, self.closed)
    }

    /// 🧲️ The piece nearest to `at`.
    pub fn nearest_piece(&self, at: Point) -> Piece {
        *self.pieces.iter().min_by(|a, b| nearest(a, at).1.total_cmp(&nearest(b, at).1)).expect("an outline has pieces")
    }

    /// 🧱️ The closed boundary as hatch vertices; `None` when the outline is open.
    pub fn boundary(&self) -> Option<Vec<DwgEditVertex>> {
        let first = self.pieces.first()?.a;
        let last = self.pieces.last()?.b;
        (self.closed || distance(first, last) <= 1e-9 * (1.0 + first[0].abs() + first[1].abs())).then(|| self.pieces.iter().map(|piece| DwgEditVertex { point: piece.a, bulge: piece.bulge }).collect())
    }

    fn samples(&self) -> impl Iterator<Item = Point> + '_ {
        self.pieces.iter().flat_map(|piece| {
            let steps: u32 = if piece.is_arc() { 16 } else { 1 };
            (0..steps).map(move |step| piece.point(f64::from(step) / f64::from(steps)))
        })
    }

    /// ⬛️ Whether `at` lies inside the closed outline (even-odd).
    pub fn contains(&self, at: Point) -> bool {
        let ring: Vec<Point> = self.samples().collect();
        (0..ring.len()).filter(|&index| {
            let (a, b) = (ring[index], ring[(index + 1) % ring.len()]);
            (a[1] > at[1]) != (b[1] > at[1]) && at[0] < a[0] + (at[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0])
        }).count() % 2 == 1
    }

    /// 📐️ The enclosed area.
    pub fn area(&self) -> f64 {
        crate::input::polygon_area(&self.samples().collect::<Vec<_>>())
    }

    /// 📍️ One point on the outline.
    pub fn start(&self) -> Point {
        self.pieces[0].a
    }
}

/// 🖊️ Canvas path segments of `pieces`, arcs as cubic curves of at most a quarter turn.
pub fn segments(pieces: &[Piece], closed: bool) -> Vec<DwgSegment> {
    let Some(first) = pieces.first() else { return Vec::new() };
    let mut out = vec![DwgSegment::Move(first.a)];
    for piece in pieces {
        let Some((center, radius, start, swept)) = piece.circle() else {
            out.push(DwgSegment::Line(piece.b));
            continue;
        };
        let count = (swept.abs() / FRAC_PI_2).ceil().max(1.0) as u32;
        let step = swept / f64::from(count);
        let handle = 4.0 / 3.0 * (step / 4.0).tan() * radius;
        for index in 0..count {
            let (from, to) = (start + step * f64::from(index), start + step * f64::from(index + 1));
            let on = |angle: f64| [center[0] + radius * angle.cos(), center[1] + radius * angle.sin()];
            let (a, b) = (on(from), on(to));
            out.push(DwgSegment::Cubic([a[0] - handle * from.sin(), a[1] + handle * from.cos()], [b[0] + handle * to.sin(), b[1] - handle * to.cos()], b));
        }
    }
    if closed { out.push(DwgSegment::Close); }
    out
}
