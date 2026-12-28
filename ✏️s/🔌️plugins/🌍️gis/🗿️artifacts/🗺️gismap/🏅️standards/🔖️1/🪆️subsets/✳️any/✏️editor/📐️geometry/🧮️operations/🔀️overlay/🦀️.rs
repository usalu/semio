//! 🔀️ Boolean operations on grid areas: the edges are noded by snap rounding, each noded edge is classified by exact
//! ray casting in `i128`, and the boundary edges of the result are chained into simple rings.

use super::Refusal;
use std::collections::{BTreeMap, HashMap};

/// 📌️ A grid point.
pub(super) type Point = [i64; 2];
/// ⭕️ A closed ring without a repeated closing vertex.
pub(super) type Ring = Vec<Point>;
/// 🔷️ A set of rings; a place is inside when an odd number of them surround it.
pub(super) type Area = Vec<Ring>;

/// 🔀️ How two areas combine.
#[derive(Clone, Copy)]
pub(super) enum Boolean {
    Union,
    Intersection,
    Difference,
}

/// 🧲️ Vertices this close to an edge, in grid units, lie on it.
const SNAP: f64 = 2.0;
const MAX_EDGES: usize = 40_000;
const MAX_PAIRS: usize = 8_000_000;
const PASSES: usize = 8;
/// 🧲️ Vertices closer than this, in grid units, are one vertex.
const MERGE: i64 = 3;

/// 🗃️ The vertices seen so far, one per neighbourhood, so that rounding cannot make crossings creep.
#[derive(Default)]
struct Vertices(HashMap<Point, Vec<Point>>);

impl Vertices {
    fn canonical(&mut self, point: Point) -> Point {
        let cell = [point[0].div_euclid(MERGE + 1), point[1].div_euclid(MERGE + 1)];
        for x in cell[0] - 1..=cell[0] + 1 {
            for y in cell[1] - 1..=cell[1] + 1 {
                let near = |other: &&Point| (other[0] - point[0]).abs() <= MERGE && (other[1] - point[1]).abs() <= MERGE;
                if let Some(&found) = self.0.get(&[x, y]).and_then(|points| points.iter().find(near)) {
                    return found;
                }
            }
        }
        self.0.entry(cell).or_default().push(point);
        point
    }
}

/// ✖️ Twice the signed area of the triangle `origin`, `a`, `b`.
pub(super) fn cross(origin: Point, a: Point, b: Point) -> i128 {
    i128::from(a[0] - origin[0]) * i128::from(b[1] - origin[1]) - i128::from(a[1] - origin[1]) * i128::from(b[0] - origin[0])
}

fn dot(origin: Point, a: Point, b: Point) -> i128 {
    i128::from(a[0] - origin[0]) * i128::from(b[0] - origin[0]) + i128::from(a[1] - origin[1]) * i128::from(b[1] - origin[1])
}

/// 📐️ Twice the signed area of a ring, positive counter-clockwise.
pub(super) fn double_area(ring: &[Point]) -> i128 {
    (0..ring.len()).map(|index| cross(ring[0], ring[index], ring[(index + 1) % ring.len()])).sum()
}

/// 🧮️ The number of edges of an area.
pub(super) fn edges(area: &Area) -> usize {
    area.iter().map(Vec::len).sum()
}

/// 🧲️ Whether `point` lies on the open segment `a`–`b` within [`SNAP`].
fn on_segment(a: Point, b: Point, point: Point) -> bool {
    let along = dot(a, b, point);
    point != a && point != b && along > 0 && along < dot(a, b, b) && (cross(a, b, point).unsigned_abs() as f64) <= SNAP * (dot(a, b, b) as f64).sqrt()
}

/// ❌️ The grid point where two segments cross properly.
fn crossing(a: Point, b: Point, c: Point, d: Point) -> Option<Point> {
    let (from, to) = (cross(c, d, a), cross(c, d, b));
    if from.signum() * to.signum() >= 0 || cross(a, b, c).signum() * cross(a, b, d).signum() >= 0 {
        return None;
    }
    let (numerator, denominator) = if from - to < 0 { (-from, to - from) } else { (from, from - to) };
    let along = |axis: usize| a[axis] + ((numerator * i128::from(b[axis] - a[axis]) * 2 + denominator).div_euclid(denominator * 2)) as i64;
    Some([along(0), along(1)])
}

/// 🕸️ Splits the edges until none crosses another or passes a vertex.
fn noded(mut edges: Vec<(Point, Point, usize)>) -> Result<Vec<(Point, Point, usize)>, Refusal> {
    let mut vertices = Vertices::default();
    for edge in &mut edges {
        *edge = (vertices.canonical(edge.0), vertices.canonical(edge.1), edge.2);
    }
    edges.retain(|edge| edge.0 != edge.1);
    for _ in 0..PASSES {
        if edges.len() > MAX_EDGES {
            return Err(Refusal::TooComplex);
        }
        let reach = SNAP.ceil() as i64;
        let wide = |axis: usize| edges.iter().map(|edge| edge.0[axis]).max().unwrap_or(0) - edges.iter().map(|edge| edge.0[axis]).min().unwrap_or(0);
        let axis = usize::from(wide(1) > wide(0));
        let other = 1 - axis;
        let low = |edge: &(Point, Point, usize), axis: usize| edge.0[axis].min(edge.1[axis]) - reach;
        let high = |edge: &(Point, Point, usize), axis: usize| edge.0[axis].max(edge.1[axis]) + reach;
        edges.sort_unstable_by_key(|edge| low(edge, axis));
        let mut cuts: Vec<Vec<Point>> = vec![Vec::new(); edges.len()];
        let (mut split, mut pairs) = (false, 0);
        for first in 0..edges.len() {
            let (a, b, _) = edges[first];
            let end = high(&edges[first], axis);
            for second in first + 1..edges.len() {
                if low(&edges[second], axis) > end {
                    break;
                }
                pairs += 1;
                if pairs > MAX_PAIRS {
                    return Err(Refusal::TooComplex);
                }
                if low(&edges[second], other) > high(&edges[first], other) || high(&edges[second], other) < low(&edges[first], other) {
                    continue;
                }
                let (c, d, _) = edges[second];
                if let Some(point) = crossing(a, b, c, d).map(|point| vertices.canonical(point)) {
                    for (index, from, to) in [(first, a, b), (second, c, d)] {
                        if point != from && point != to {
                            cuts[index].push(point);
                            split = true;
                        }
                    }
                }
                for (index, from, to, point) in [(first, a, b, c), (first, a, b, d), (second, c, d, a), (second, c, d, b)] {
                    if on_segment(from, to, point) {
                        cuts[index].push(point);
                        split = true;
                    }
                }
            }
        }
        if !split {
            return Ok(edges);
        }
        edges = edges
            .into_iter()
            .zip(cuts)
            .flat_map(|((a, b, side), mut cuts)| {
                cuts.sort_unstable_by_key(|&point| dot(a, b, point));
                cuts.dedup();
                let path: Vec<Point> = std::iter::once(a).chain(cuts).chain(std::iter::once(b)).collect();
                path.windows(2).filter(|pair| pair[0] != pair[1]).map(|pair| (pair[0], pair[1], side)).collect::<Vec<_>>()
            })
            .collect();
    }
    Err(Refusal::TooComplex)
}

/// 🔀️ The boundary of `first` and `second` combined: outer rings counter-clockwise, holes clockwise.
pub(super) fn combine(first: &Area, second: &Area, operation: Boolean) -> Result<Area, Refusal> {
    let mut input = Vec::new();
    for (side, area) in [first, second].into_iter().enumerate() {
        for ring in area {
            input.extend((0..ring.len()).map(|index| (ring[index], ring[(index + 1) % ring.len()], side)).filter(|edge| edge.0 != edge.1));
        }
    }
    let mut merged: BTreeMap<(Point, Point), [bool; 2]> = BTreeMap::new();
    for (a, b, side) in noded(input)? {
        let key = if (a[1], a[0]) <= (b[1], b[0]) { (a, b) } else { (b, a) };
        merged.entry(key).or_default()[side] ^= true;
    }
    merged.retain(|_, odd| odd[0] || odd[1]);
    let edges: Vec<((Point, Point), [bool; 2])> = merged.into_iter().collect();
    let (bottom, top) = edges.iter().fold((i64::MAX, i64::MIN), |(bottom, top), ((a, b), _)| (bottom.min(a[1]), top.max(b[1])));
    let slabs = (edges.len() as f64).sqrt() as i64 + 1;
    let height = (top.saturating_sub(bottom) / slabs).max(1);
    let slab = |doubled: i64| ((doubled.div_euclid(2) - bottom) / height) as usize;
    let mut index: HashMap<usize, Vec<usize>> = HashMap::new();
    for (at, ((a, b), _)) in edges.iter().enumerate() {
        for row in slab(a[1] * 2)..=slab(b[1] * 2) {
            index.entry(row).or_default().push(at);
        }
    }
    let twice = |point: Point| [point[0] * 2, point[1] * 2];
    let inside = |sides: [bool; 2]| match operation {
        Boolean::Union => sides[0] || sides[1],
        Boolean::Intersection => sides[0] && sides[1],
        Boolean::Difference => sides[0] && !sides[1],
    };
    let mut boundary = Vec::new();
    for (at, &((a, b), own)) in edges.iter().enumerate() {
        let middle = [a[0] + b[0], a[1] + b[1]];
        let mut plus = [false; 2];
        for &other in index.get(&slab(middle[1])).map_or(&[][..], Vec::as_slice) {
            let ((from, to), odd) = edges[other];
            if other != at && from[1] * 2 <= middle[1] && middle[1] < to[1] * 2 && cross(twice(from), twice(to), middle) > 0 {
                plus = [plus[0] ^ odd[0], plus[1] ^ odd[1]];
            }
        }
        let flipped = [plus[0] ^ own[0], plus[1] ^ own[1]];
        let (left, right) = if a[1] == b[1] { (plus, flipped) } else { (flipped, plus) };
        match (inside(left), inside(right)) {
            (true, false) => boundary.push((a, b)),
            (false, true) => boundary.push((b, a)),
            _ => {}
        }
    }
    Ok(chained(boundary))
}

/// 🧭️ Orders `left` and `right` by their counter-clockwise angle from `reference`.
fn turn(reference: Point, left: Point, right: Point) -> std::cmp::Ordering {
    let zero = [0, 0];
    let half = |direction: Point| {
        let side = cross(zero, reference, direction);
        u8::from(!(side > 0 || side == 0 && dot(zero, reference, direction) < 0))
    };
    half(left).cmp(&half(right)).then_with(|| 0.cmp(&cross(zero, left, right)))
}

/// 🔗️ Chains directed boundary edges, turning as sharply as possible so that rings touching in a point stay apart.
fn chained(boundary: Vec<(Point, Point)>) -> Area {
    let mut from: HashMap<Point, Vec<usize>> = HashMap::new();
    for (at, (start, _)) in boundary.iter().enumerate() {
        from.entry(*start).or_default().push(at);
    }
    let mut used = vec![false; boundary.len()];
    let mut rings = Vec::new();
    for start in 0..boundary.len() {
        let mut walk: Ring = Vec::new();
        let mut seen: HashMap<Point, usize> = HashMap::new();
        let mut current = (!used[start]).then_some(start);
        while let Some(at) = current {
            used[at] = true;
            let (tail, head) = boundary[at];
            seen.insert(tail, walk.len());
            walk.push(tail);
            if let Some(&loop_start) = seen.get(&head) {
                let ring: Ring = walk.split_off(loop_start);
                for point in &ring {
                    seen.remove(point);
                }
                rings.push(ring);
            }
            let back = [tail[0] - head[0], tail[1] - head[1]];
            let direction = |next: usize| [boundary[next].1[0] - head[0], boundary[next].1[1] - head[1]];
            current = from.get(&head).and_then(|out| out.iter().copied().filter(|&next| !used[next]).max_by(|&left, &right| turn(back, direction(left), direction(right))));
        }
    }
    rings.into_iter().filter_map(tidied).collect()
}

/// 🧹️ The ring without vertices on a straight line; `None` when no area is left.
fn tidied(mut ring: Ring) -> Option<Ring> {
    let mut index = 0;
    while ring.len() > 3 && index < ring.len() {
        let (before, after) = (ring[(index + ring.len() - 1) % ring.len()], ring[(index + 1) % ring.len()]);
        if on_segment(before, after, ring[index]) {
            ring.remove(index);
            index = index.saturating_sub(1);
        } else {
            index += 1;
        }
    }
    let perimeter: f64 = (0..ring.len()).map(|at| (dot(ring[at], ring[(at + 1) % ring.len()], ring[(at + 1) % ring.len()]) as f64).sqrt()).sum();
    (ring.len() > 2 && double_area(&ring).unsigned_abs() as f64 > SNAP * perimeter).then_some(ring)
}

/// 📍️ Whether the doubled point `middle` lies inside `ring`.
fn surrounds(ring: &[Point], middle: Point) -> bool {
    (0..ring.len()).fold(false, |inside, index| {
        let (a, b) = (ring[index], ring[(index + 1) % ring.len()]);
        let (from, to) = if a[1] <= b[1] { (a, b) } else { (b, a) };
        inside ^ (from[1] * 2 <= middle[1] && middle[1] < to[1] * 2 && cross([from[0] * 2, from[1] * 2], [to[0] * 2, to[1] * 2], middle) > 0)
    })
}

/// 🧩️ Groups the rings of a combined area into outer rings with their holes, the largest first.
pub(super) fn polygons(area: Area) -> Vec<(Ring, Vec<Ring>)> {
    let (mut outers, holes): (Vec<Ring>, Vec<Ring>) = area.into_iter().partition(|ring| double_area(ring) > 0);
    outers.sort_by_key(|ring| double_area(ring));
    let mut shapes: Vec<(Ring, Vec<Ring>)> = outers.into_iter().map(|outer| (outer, Vec::new())).collect();
    for hole in holes {
        let middle = [hole[0][0] + hole[1][0], hole[0][1] + hole[1][1]];
        if let Some((_, holes)) = shapes.iter_mut().find(|(outer, _)| surrounds(outer, middle)) {
            holes.push(hole);
        }
    }
    shapes.reverse();
    shapes
}

/// 🚷️ Whether two segments touch anywhere but in a shared end vertex.
pub(super) fn conflict(a: Point, b: Point, c: Point, d: Point) -> bool {
    crossing(a, b, c, d).is_some() || on_segment(a, b, c) || on_segment(a, b, d) || on_segment(c, d, a) || on_segment(c, d, b) || (a == c && b == d) || (a == d && b == c)
}

/// 📍️ Whether the grid point `point` lies inside `ring`.
pub(super) fn contains(ring: &[Point], point: Point) -> bool {
    surrounds(ring, [point[0] * 2, point[1] * 2])
}
