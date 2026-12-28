//! 🧮️ Pure geometry operations of the map editor: buffer, simplify, convex hull, centroid and the boolean operations on
//! regions, computed on a fine integer grid in a local equirectangular projection around the input. Straight edges stay
//! straight in longitude and latitude and the antimeridian is crossed the short way. Free of dependencies.

#[path = "🔀️overlay/🦀️.rs"]
mod overlay;
#[path = "✂️simplify/🦀️.rs"]
mod simplify;

use overlay::{Area, Boolean, Point, Ring};
use std::collections::{HashMap, VecDeque};

/// 📍️ A longitude and latitude in degrees.
pub type LonLat = [f64; 2];

/// 🌍️ The mean earth radius distances are measured on, in metres.
pub const EARTH_RADIUS_METRES: f64 = 6_371_008.8;
/// 🚧️ The most input vertices one operation accepts.
pub const MAX_VERTICES: usize = 20_000;
/// 🚧️ The most route and ring segments one buffer accepts, after thinning.
pub const MAX_BUFFER_SEGMENTS: usize = 2_000;
/// 🚧️ The most features one operation produces.
pub const MAX_PARTS: usize = 256;
/// 🚧️ The distances in metres a buffer accepts.
pub const BUFFER_METRES: (f64, f64) = (1.0, 1_000_000.0);

/// 📏️ Grid units per metre.
const UNITS: f64 = 10_000.0;
const CIRCLE_VERTICES: usize = 64;

/// 🔷️ A region: its outer ring and its holes, each without a repeated closing vertex.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shape {
    pub outer: Vec<LonLat>,
    pub holes: Vec<Vec<LonLat>>,
}

/// 🗺️ One input geometry.
#[derive(Clone, Debug, PartialEq)]
pub enum Geometry {
    Point(LonLat),
    Line(Vec<LonLat>),
    Area(Shape),
}

/// 🛠️ What to compute. `Difference` is the first region without all others.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Operation {
    Buffer(f64),
    Simplify(f64),
    Hull,
    Centroid,
    Union,
    Intersection,
    Difference,
}

/// 📤️ The result of an [`Operation`].
#[derive(Clone, Debug, PartialEq)]
pub enum Output {
    /// 🔷️ New regions.
    Regions(Vec<Shape>),
    /// 📍️ New positions, each with the index of its source geometry.
    Positions(Vec<(usize, LonLat)>),
    /// ✂️ Per changed source geometry, the retained vertex indices of its line, or of its outer ring and holes.
    Retained(Vec<(usize, Vec<Vec<usize>>)>),
}

/// 🚫️ Why an operation is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// 🕳️ The selection lacks the geometry the operation needs.
    Selection,
    TooManyVertices,
    TooComplex,
    TooManyParts,
    /// 📏️ The distance or tolerance is out of range.
    Distance,
    /// 🌐️ The input spans more than half the globe or reaches a pole.
    Extent,
    /// ⭕️ The result has no area.
    Empty,
    /// ➖️ All points lie on one line.
    Flat,
    /// 🟰️ There is nothing to change.
    Unchanged,
}

/// 🧭️ The local projection: metres east and north of an origin, snapped to the grid.
struct Frame {
    lon: f64,
    lat: f64,
    east: f64,
    north: f64,
    originals: HashMap<Point, LonLat>,
}

impl Frame {
    fn snap(&self, [lon, lat]: LonLat) -> Point {
        [((lon - self.lon) * self.east * UNITS).round() as i64, ((lat - self.lat) * self.north * UNITS).round() as i64]
    }

    fn keep(&mut self, vertex: LonLat) -> Point {
        let point = self.snap(vertex);
        self.originals.entry(point).or_insert(vertex);
        point
    }

    fn lon_lat(&self, point: Point) -> LonLat {
        let [lon, lat] = self.originals.get(&point).copied().unwrap_or_else(|| {
            let round = |degrees: f64| (degrees * 1e9).round() / 1e9;
            [round(self.lon + point[0] as f64 / UNITS / self.east), round(self.lat + point[1] as f64 / UNITS / self.north)]
        });
        [if lon > 180.0 { lon - 360.0 } else if lon < -180.0 { lon + 360.0 } else { lon }, lat]
    }
}

/// ↔️ `lon` moved by whole turns to within half a turn of `near`.
fn near(lon: f64, near: f64) -> f64 {
    lon - ((lon - near) / 360.0).round() * 360.0
}

/// 🪢️ A path whose every step takes the short way, starting near `reference`.
fn unwrapped(path: &[LonLat], mut reference: f64) -> Vec<LonLat> {
    path.iter()
        .map(|&[lon, lat]| {
            reference = near(lon, reference);
            [reference, lat]
        })
        .collect()
}

/// 🧹️ The geometry with continuous longitudes around `reference`.
fn continuous(geometry: &Geometry, reference: f64) -> Geometry {
    match geometry {
        Geometry::Point([lon, lat]) => Geometry::Point([near(*lon, reference), *lat]),
        Geometry::Line(path) => Geometry::Line(unwrapped(path, reference)),
        Geometry::Area(shape) => {
            let outer = unwrapped(&shape.outer, reference);
            let start = outer.first().map_or(reference, |vertex| vertex[0]);
            let holes = shape.holes.iter().map(|hole| unwrapped(hole, start)).collect();
            Geometry::Area(Shape { outer, holes })
        }
    }
}

fn paths(geometry: &Geometry) -> Vec<&[LonLat]> {
    match geometry {
        Geometry::Point(point) => vec![std::slice::from_ref(point)],
        Geometry::Line(path) => vec![path],
        Geometry::Area(shape) => std::iter::once(shape.outer.as_slice()).chain(shape.holes.iter().map(Vec::as_slice)).collect(),
    }
}

/// ⭕️ The point `metres` away from `from` towards `bearing`, with a longitude continuous around it.
fn destination([lon, lat]: LonLat, bearing: f64, metres: f64) -> LonLat {
    let (angle, lat) = (metres / EARTH_RADIUS_METRES, lat.to_radians());
    let end = (lat.sin() * angle.cos() + lat.cos() * angle.sin() * bearing.cos()).asin();
    let turn = (bearing.sin() * angle.sin() * lat.cos()).atan2(angle.cos() - lat.sin() * end.sin());
    [lon + turn.to_degrees(), end.to_degrees()]
}

/// 📐️ The convex hull of grid points (Andrew's monotone chain), counter-clockwise and without collinear vertices.
fn convex_hull(mut points: Vec<Point>) -> Ring {
    points.sort_unstable();
    points.dedup();
    if points.len() < 3 {
        return points;
    }
    let mut hull: Ring = Vec::new();
    for pass in 0..2 {
        let start = hull.len();
        for index in 0..points.len() {
            let point = points[if pass == 0 { index } else { points.len() - 1 - index }];
            while hull.len() >= start + 2 && overlay::cross(hull[hull.len() - 2], hull[hull.len() - 1], point) <= 0 {
                hull.pop();
            }
            hull.push(point);
        }
        hull.pop();
    }
    hull
}

/// ⚖️ The area centroid of rings (holes wound against their outer ring), or else the length or vertex centroid of paths.
fn centroid(rings: &[Ring], closed: bool) -> Point {
    let origin = rings[0][0];
    let (mut area, mut length, mut count) = (0.0, 0.0, 0.0);
    let (mut by_area, mut by_length, mut by_count) = ([0.0; 2], [0.0; 2], [0.0; 2]);
    for (at, ring) in rings.iter().enumerate() {
        let local: Vec<[f64; 2]> = ring.iter().map(|point| [(point[0] - origin[0]) as f64, (point[1] - origin[1]) as f64]).collect();
        let segments = if closed { local.len() } else { local.len() - 1 };
        let turn = (overlay::double_area(ring).signum() * if at == 0 { 1 } else { -1 }) as f64;
        for index in 0..segments {
            let (from, to) = (local[index], local[(index + 1) % local.len()]);
            let cross = (from[0] * to[1] - to[0] * from[1]) * turn;
            let span = (to[0] - from[0]).hypot(to[1] - from[1]);
            area += cross;
            length += span;
            for axis in 0..2 {
                by_area[axis] += (from[axis] + to[axis]) * cross;
                by_length[axis] += (from[axis] + to[axis]) / 2.0 * span;
            }
        }
        for point in &local {
            count += 1.0;
            by_count = [by_count[0] + point[0], by_count[1] + point[1]];
        }
    }
    let mean = if closed && area.abs() > 0.0 { [by_area[0] / area / 3.0, by_area[1] / area / 3.0] } else if length > 0.0 { [by_length[0] / length, by_length[1] / length] } else { [by_count[0] / count, by_count[1] / count] };
    [origin[0] + mean[0].round() as i64, origin[1] + mean[1].round() as i64]
}

enum Plan {
    /// ✅️ A finished result.
    Done(Output),
    /// 🧩️ Areas still to be merged pairwise by union, then an optional region the union is subtracted from.
    Merge { queue: VecDeque<Area>, from: Option<Area> },
    /// 🔁️ Areas still to be intersected into the first.
    Intersect { queue: VecDeque<Area> },
    /// ✂️ Geometries still to be simplified.
    Simplify { queue: VecDeque<(usize, Vec<Vec<Point>>, bool)>, tolerance: f64, retained: Vec<(usize, Vec<Vec<usize>>)> },
}

/// ⏳️ One operation in bounded steps.
pub struct Task {
    frame: Frame,
    plan: Plan,
}

impl Task {
    /// 🚪️ Validates and projects the input.
    pub fn new(operation: Operation, input: &[Geometry]) -> Result<Self, Refusal> {
        let vertices: usize = input.iter().flat_map(paths).map(<[LonLat]>::len).sum();
        if vertices > MAX_VERTICES {
            return Err(Refusal::TooManyVertices);
        }
        let reference = input.iter().flat_map(paths).find_map(|path| path.first()).ok_or(Refusal::Selection)?[0];
        let input: Vec<Geometry> = input.iter().map(|geometry| continuous(geometry, reference)).collect();
        let (mut low, mut high) = ([f64::MAX; 2], [f64::MIN; 2]);
        for vertex in input.iter().flat_map(paths).flatten() {
            for axis in 0..2 {
                low[axis] = low[axis].min(vertex[axis]);
                high[axis] = high[axis].max(vertex[axis]);
            }
        }
        if high[0] - low[0] > 180.0 || low[1] < -90.0 || high[1] > 90.0 {
            return Err(Refusal::Extent);
        }
        let north = EARTH_RADIUS_METRES.to_radians();
        let lat = (low[1] + high[1]) / 2.0;
        let mut frame = Frame { lon: (low[0] + high[0]) / 2.0, lat, east: north * lat.to_radians().cos().max(0.01), north, originals: HashMap::new() };
        let plan = match operation {
            Operation::Buffer(metres) => buffer(&mut frame, &input, metres, low[1], high[1])?,
            Operation::Simplify(metres) => simplification(&mut frame, &input, metres)?,
            Operation::Hull => {
                let points: Vec<Point> = input.iter().flat_map(paths).flatten().map(|&vertex| frame.keep(vertex)).collect();
                let hull = convex_hull(points);
                if hull.len() < 3 {
                    return Err(Refusal::Flat);
                }
                let outer = hull.into_iter().map(|point| frame.lon_lat(point)).collect();
                Plan::Done(Output::Regions(vec![Shape { outer, holes: Vec::new() }]))
            }
            Operation::Centroid => centroids(&mut frame, &input)?,
            Operation::Union | Operation::Intersection | Operation::Difference => {
                let mut areas: VecDeque<Area> = input.iter().filter_map(|geometry| matches!(geometry, Geometry::Area(_)).then(|| paths(geometry).into_iter().map(|ring| ring.iter().map(|&vertex| frame.keep(vertex)).collect()).collect())).collect();
                if areas.len() < 2 {
                    return Err(Refusal::Selection);
                }
                match operation {
                    Operation::Union => Plan::Merge { queue: areas, from: None },
                    Operation::Intersection => Plan::Intersect { queue: areas },
                    _ => {
                        let from = areas.pop_front();
                        Plan::Merge { queue: areas, from }
                    }
                }
            }
        };
        Ok(Self { frame, plan })
    }

    /// 👣️ Works until about `budget` edges are processed; `Some` once finished.
    pub fn step(&mut self, budget: usize) -> Result<Option<Output>, Refusal> {
        let mut spent = 0;
        while spent <= budget {
            match &mut self.plan {
                Plan::Done(output) => return Ok(Some(output.clone())),
                Plan::Merge { queue, from } => match (queue.pop_front(), queue.pop_front()) {
                    (Some(first), Some(second)) => {
                        spent += overlay::edges(&first) + overlay::edges(&second);
                        queue.push_back(overlay::combine(&first, &second, Boolean::Union)?);
                    }
                    (Some(union), None) => {
                        let area = match from.take() {
                            Some(from) => overlay::combine(&from, &union, Boolean::Difference)?,
                            None => overlay::combine(&union, &Vec::new(), Boolean::Union)?,
                        };
                        self.plan = Plan::Done(regions(&self.frame, area)?);
                    }
                    _ => return Err(Refusal::Empty),
                },
                Plan::Intersect { queue } => match (queue.pop_front(), queue.pop_front()) {
                    (Some(first), Some(second)) => {
                        spent += overlay::edges(&first) + overlay::edges(&second);
                        let shared = overlay::combine(&first, &second, Boolean::Intersection)?;
                        if shared.is_empty() {
                            return Err(Refusal::Empty);
                        }
                        queue.push_front(shared);
                    }
                    (Some(area), None) => self.plan = Plan::Done(regions(&self.frame, area)?),
                    _ => return Err(Refusal::Empty),
                },
                Plan::Simplify { queue, tolerance, retained } => match queue.pop_front() {
                    Some((source, rings, closed)) => {
                        spent += rings.iter().map(Vec::len).sum::<usize>();
                        let kept = if closed { simplify::region(&rings, *tolerance)? } else { vec![simplify::line(&rings[0], *tolerance)] };
                        if kept.iter().zip(&rings).any(|(kept, ring)| kept.len() < ring.len()) {
                            retained.push((source, kept));
                        }
                    }
                    None if retained.is_empty() => return Err(Refusal::Unchanged),
                    None => self.plan = Plan::Done(Output::Retained(std::mem::take(retained))),
                },
            }
        }
        Ok(None)
    }
}

/// 🏁️ Runs a whole operation at once.
pub fn run(operation: Operation, input: &[Geometry]) -> Result<Output, Refusal> {
    let mut task = Task::new(operation, input)?;
    loop {
        if let Some(output) = task.step(usize::MAX - 1)? {
            return Ok(output);
        }
    }
}

fn regions(frame: &Frame, area: Area) -> Result<Output, Refusal> {
    let shapes = overlay::polygons(area);
    if shapes.is_empty() {
        return Err(Refusal::Empty);
    }
    if shapes.len() > MAX_PARTS {
        return Err(Refusal::TooManyParts);
    }
    let ring = |ring: Ring| ring.into_iter().map(|point| frame.lon_lat(point)).collect();
    Ok(Output::Regions(shapes.into_iter().map(|(outer, holes)| Shape { outer: ring(outer), holes: holes.into_iter().map(ring).collect() }).collect()))
}

/// 🛟️ The union of the discs of radius `metres` along every path, and of the regions themselves.
fn buffer(frame: &mut Frame, input: &[Geometry], metres: f64, south: f64, north: f64) -> Result<Plan, Refusal> {
    if !(BUFFER_METRES.0..=BUFFER_METRES.1).contains(&metres) {
        return Err(Refusal::Distance);
    }
    let margin = (metres / EARTH_RADIUS_METRES).to_degrees();
    if south - margin < -89.0 || north + margin > 89.0 {
        return Err(Refusal::Extent);
    }
    let mut queue = VecDeque::new();
    let mut segments = 0;
    let disc = |vertex: LonLat| (0..CIRCLE_VERTICES).map(move |step| destination(vertex, step as f64 / CIRCLE_VERTICES as f64 * std::f64::consts::TAU, metres));
    for geometry in input {
        if matches!(geometry, Geometry::Area(_)) {
            queue.push_back(paths(geometry).into_iter().map(|ring| ring.iter().map(|&vertex| frame.keep(vertex)).collect()).collect());
        }
        for path in paths(geometry) {
            let mut path = path.to_vec();
            if matches!(geometry, Geometry::Line(_)) {
                let points: Vec<Point> = path.iter().map(|&vertex| frame.snap(vertex)).collect();
                path = simplify::line(&points, metres / 200.0 * UNITS).into_iter().map(|index| path[index]).collect();
            } else if let (Geometry::Area(_), Some(&first)) = (geometry, path.first()) {
                path.push(first);
            }
            if path.len() == 1 {
                queue.push_back(vec![convex_hull(disc(path[0]).map(|vertex| frame.snap(vertex)).collect())]);
                segments += 1;
            }
            for pair in path.windows(2) {
                let pieces = ((pair[1][1] - pair[0][1]).abs() / 0.5).ceil().max(1.0);
                let at = |piece: f64| [pair[0][0] + (pair[1][0] - pair[0][0]) * piece / pieces, pair[0][1] + (pair[1][1] - pair[0][1]) * piece / pieces];
                for piece in 0..pieces as usize {
                    segments += 1;
                    if segments > MAX_BUFFER_SEGMENTS {
                        return Err(Refusal::TooManyVertices);
                    }
                    let capsule = disc(at(piece as f64)).chain(disc(at(piece as f64 + 1.0))).map(|vertex| frame.snap(vertex)).collect();
                    queue.push_back(vec![convex_hull(capsule)]);
                }
            }
        }
    }
    if queue.is_empty() {
        return Err(Refusal::Selection);
    }
    Ok(Plan::Merge { queue, from: None })
}

fn simplification(frame: &mut Frame, input: &[Geometry], metres: f64) -> Result<Plan, Refusal> {
    if !(metres > 0.0 && metres <= BUFFER_METRES.1) {
        return Err(Refusal::Distance);
    }
    let queue: VecDeque<_> = input
        .iter()
        .enumerate()
        .filter(|(_, geometry)| !matches!(geometry, Geometry::Point(_)))
        .map(|(source, geometry)| (source, paths(geometry).into_iter().map(|path| path.iter().map(|&vertex| frame.snap(vertex)).collect()).collect::<Vec<Vec<Point>>>(), matches!(geometry, Geometry::Area(_))))
        .filter(|(_, rings, _)| rings.iter().all(|ring| !ring.is_empty()))
        .collect();
    if queue.is_empty() {
        return Err(Refusal::Selection);
    }
    Ok(Plan::Simplify { queue, tolerance: metres * UNITS, retained: Vec::new() })
}

/// 🎯️ One centroid per route and region; a selection of positions alone has one common centroid.
fn centroids(frame: &mut Frame, input: &[Geometry]) -> Result<Plan, Refusal> {
    let grid = |frame: &Frame, path: &[LonLat]| path.iter().map(|&vertex| frame.snap(vertex)).collect::<Ring>();
    let mut positions = Vec::new();
    for (source, geometry) in input.iter().enumerate() {
        if !matches!(geometry, Geometry::Point(_)) {
            let rings: Vec<Ring> = paths(geometry).into_iter().map(|path| grid(frame, path)).filter(|ring| !ring.is_empty()).collect();
            if !rings.is_empty() {
                positions.push((source, frame.lon_lat(centroid(&rings, matches!(geometry, Geometry::Area(_))))));
            }
        }
    }
    if positions.is_empty() {
        let points: Ring = input.iter().flat_map(paths).flatten().map(|&vertex| frame.snap(vertex)).collect();
        if points.len() < 2 {
            return Err(Refusal::Selection);
        }
        let parts: Vec<Ring> = points.into_iter().map(|point| vec![point]).collect();
        positions.push((0, frame.lon_lat(centroid(&parts, false))));
    }
    if positions.len() > MAX_PARTS {
        return Err(Refusal::TooManyParts);
    }
    Ok(Plan::Done(Output::Positions(positions)))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
