//! 🗺️ Topology of straight-sided region rings.

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TopologyError {
    Outline,
    Hole(usize),
    HoleOutside(usize),
    HolesOverlap(usize, usize),
}

impl fmt::Display for TopologyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Outline => formatter.write_str("the outline must be a simple polygon"),
            Self::Hole(hole) => write!(formatter, "opening {hole} must be a simple polygon"),
            Self::HoleOutside(hole) => write!(formatter, "opening {hole} leaves or consumes the outline"),
            Self::HolesOverlap(first, second) => write!(formatter, "openings {first} and {second} overlap"),
        }
    }
}

/// 🧩 Whether a hole can touch the outline to form a notch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoleBoundary {
    AllowNotches,
    InteriorOnly,
}

type Point = [f64; 2];
type Edge = (Point, Point);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Location {
    Outside,
    Boundary,
    Inside,
}

fn edges(ring: &[Point]) -> impl Iterator<Item = Edge> + '_ {
    ring.iter().copied().zip(ring.iter().copied().cycle().skip(1)).take(ring.len())
}

fn within_bounds((a, b): Edge, p: Point) -> bool {
    p[0] >= a[0].min(b[0]) && p[0] <= a[0].max(b[0]) && p[1] >= a[1].min(b[1]) && p[1] <= a[1].max(b[1])
}

fn on(edge: Edge, point: Point) -> bool {
    within_bounds(edge, point) && super::orient2d(edge.0, edge.1, point) == 0.0
}

fn boxes_overlap((a, b): Edge, (c, d): Edge) -> bool {
    (0..2).all(|axis| a[axis].min(b[axis]) <= c[axis].max(d[axis]) && c[axis].min(d[axis]) <= a[axis].max(b[axis]))
}

fn proper_crossing((a, b): Edge, (c, d): Edge) -> bool {
    if !boxes_overlap((a, b), (c, d)) {
        return false;
    }
    let opposite = |left: f64, right: f64| (left > 0.0 && right < 0.0) || (left < 0.0 && right > 0.0);
    opposite(super::orient2d(a, b, c), super::orient2d(a, b, d)) && opposite(super::orient2d(c, d, a), super::orient2d(c, d, b))
}

fn meets(first: Edge, second: Edge) -> bool {
    boxes_overlap(first, second) && (proper_crossing(first, second) || on(first, second.0) || on(first, second.1) || on(second, first.0) || on(second, first.1))
}

fn simple(ring: &[Point]) -> bool {
    if ring.len() < 3 || ring.iter().flatten().any(|value| !value.is_finite()) {
        return false;
    }
    let boundary: Vec<_> = edges(ring).collect();
    if boundary.iter().any(|(start, end)| start == end) {
        return false;
    }
    for (i, first) in boundary.iter().enumerate() {
        for (j, second) in boundary.iter().enumerate().skip(i + 1) {
            let ((a, b), (c, d)) = (*first, *second);
            if j == i + 1 || (i == 0 && j + 1 == boundary.len()) {
                let (shared, left, right) = if j == i + 1 { (b, a, d) } else { (a, b, c) };
                if on((shared, left), right) || on((shared, right), left) {
                    return false;
                }
            } else if meets(*first, *second) {
                return false;
            }
        }
    }
    ring[2..].iter().any(|point| super::orient2d(ring[0], ring[1], *point) != 0.0)
}

fn location(point: Point, ring: &[Point]) -> Location {
    let mut inside = false;
    for (a, b) in edges(ring) {
        if on((a, b), point) {
            return Location::Boundary;
        }
        if (a[1] > point[1]) == (b[1] > point[1]) {
            continue;
        }
        let side = super::orient2d(a, b, point);
        if (b[1] > a[1] && side > 0.0) || (b[1] < a[1] && side < 0.0) {
            inside = !inside;
        }
    }
    if inside { Location::Inside } else { Location::Outside }
}

/// 📍 Splits a segment at boundary vertices before classifying each open piece by its midpoint.
fn segment_locations((a, b): Edge, ring: &[Point]) -> Vec<Location> {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let mut cuts = vec![0.0, 1.0];
    for point in ring.iter().copied().filter(|point| on((a, b), *point)) {
        cuts.push(if dx.abs() >= dy.abs() { (point[0] - a[0]) / dx } else { (point[1] - a[1]) / dy });
    }
    cuts.sort_by(f64::total_cmp);
    cuts.dedup();
    cuts.windows(2).map(|interval| {
        let middle = (interval[0] + interval[1]) * 0.5;
        location([a[0] + middle * dx, a[1] + middle * dy], ring)
    }).collect()
}

fn traces_same_boundary(first: &[Point], second: &[Point]) -> bool {
    first.iter().all(|point| location(*point, second) == Location::Boundary)
        && edges(first).all(|edge| segment_locations(edge, second).iter().all(|at| *at == Location::Boundary))
}

fn lies_inside(hole: &[Point], outline: &[Point], boundary: HoleBoundary) -> bool {
    match boundary {
        HoleBoundary::InteriorOnly => edges(hole).all(|edge| {
            location(edge.0, outline) == Location::Inside && edges(outline).all(|outer| !meets(edge, outer))
        }),
        HoleBoundary::AllowNotches => !traces_same_boundary(hole, outline) && edges(hole).all(|edge| {
            location(edge.0, outline) != Location::Outside
                && edges(outline).all(|outer| !proper_crossing(edge, outer))
                && !segment_locations(edge, outline).contains(&Location::Outside)
        }),
    }
}

fn shares_interior(first: &[Point], second: &[Point]) -> bool {
    let enters = |source: &[Point], target: &[Point]| edges(source).any(|edge| {
        location(edge.0, target) == Location::Inside || segment_locations(edge, target).contains(&Location::Inside)
    });
    traces_same_boundary(first, second)
        || edges(first).any(|edge| edges(second).any(|other| proper_crossing(edge, other)))
        || enters(first, second) || enters(second, first)
}

/// 🛡️ Checks simple rings, hole containment and disjoint hole interiors.
pub fn polygon_topology(outline: &[Point], holes: &[Vec<Point>], boundary: HoleBoundary) -> Result<(), TopologyError> {
    if !simple(outline) {
        return Err(TopologyError::Outline);
    }
    for (index, hole) in holes.iter().enumerate() {
        if !simple(hole) {
            return Err(TopologyError::Hole(index));
        }
        if !lies_inside(hole, outline, boundary) {
            return Err(TopologyError::HoleOutside(index));
        }
        if let Some(other) = holes[..index].iter().position(|other| shares_interior(hole, other)) {
            return Err(TopologyError::HolesOverlap(other, index));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ring(text: &str) -> Vec<Point> { text.split(';').map(|pair| { let (x,y)=pair.split_once(',').unwrap(); [x.parse().unwrap(),y.parse().unwrap()] }).collect() }
    #[test]
    fn neutral_topology_cases() {
        for line in include_str!("🧪️tests/🧫️fixtures/🔣️topology.txt").lines() {
            let fields: Vec<_> = line.split('|').collect();
            let outline=ring(fields[2]);
            let holes: Vec<_> = fields[3].split('/').filter(|s| !s.is_empty()).map(ring).collect();
            assert_eq!(polygon_topology(&outline,&holes,HoleBoundary::AllowNotches).is_ok(), fields[1]=="valid", "{}",fields[0]);
        }
    }
}
