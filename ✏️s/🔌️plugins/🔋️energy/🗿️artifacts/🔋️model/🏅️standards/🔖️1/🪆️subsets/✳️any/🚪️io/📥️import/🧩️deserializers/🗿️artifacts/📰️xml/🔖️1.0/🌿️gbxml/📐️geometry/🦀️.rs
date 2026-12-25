//! 📐️ Polygon orientation of gbXML shells: which side of a face points out of its space.

pub type Point = [f64; 3];

pub fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// 🧭️ Newell's area weighted normal; its length is twice the polygon area.
pub fn newell(ring: &[Point]) -> Point {
    let mut normal = [0.0; 3];
    for (index, a) in ring.iter().enumerate() {
        let b = ring[(index + 1) % ring.len()];
        normal[0] += (a[1] - b[1]) * (a[2] + b[2]);
        normal[1] += (a[2] - b[2]) * (a[0] + b[0]);
        normal[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    normal
}

pub fn area(ring: &[Point]) -> f64 {
    let normal = newell(ring);
    dot(normal, normal).sqrt() / 2.0
}

fn unit(vector: Point) -> Option<Point> {
    let length = dot(vector, vector).sqrt();
    (length > 1e-12).then(|| [vector[0] / length, vector[1] / length, vector[2] / length])
}

/// 🔎️ Whether `point`, lying in the plane of `ring`, is inside it: even-odd in the projection along the dominant normal axis.
fn contains(ring: &[Point], normal: Point, point: Point) -> bool {
    let drop = (0..3).max_by(|a, b| normal[*a].abs().total_cmp(&normal[*b].abs())).unwrap_or(2);
    let flat = |value: Point| match drop {
        0 => (value[1], value[2]),
        1 => (value[2], value[0]),
        _ => (value[0], value[1]),
    };
    let (x, y) = flat(point);
    let mut inside = false;
    for (index, a) in ring.iter().enumerate() {
        let ((ax, ay), (bx, by)) = (flat(*a), flat(ring[(index + 1) % ring.len()]));
        if (ay > y) != (by > y) && x < ax + (y - ay) / (by - ay) * (bx - ax) {
            inside = !inside;
        }
    }
    inside
}

/// 📍️ A point strictly inside a possibly concave polygon.
fn interior_point(ring: &[Point], normal: Point) -> Point {
    let count = ring.len();
    (0..count)
        .map(|index| {
            let (a, b, c) = (ring[index], ring[(index + 1) % count], ring[(index + 2) % count]);
            [(a[0] + b[0] + c[0]) / 3.0, (a[1] + b[1] + c[1]) / 3.0, (a[2] + b[2] + c[2]) / 3.0]
        })
        .find(|candidate| contains(ring, normal, *candidate))
        .unwrap_or(ring[0])
}

fn ray_hits(origin: Point, direction: Point, ring: &[Point]) -> bool {
    let Some(normal) = unit(newell(ring)) else { return false };
    let slope = dot(normal, direction);
    if slope.abs() < 1e-9 {
        return false;
    }
    let distance = dot(normal, sub(ring[0], origin)) / slope;
    distance > 1e-6 && contains(ring, normal, [origin[0] + direction[0] * distance, origin[1] + direction[1] * distance, origin[2] + direction[2] * distance])
}

/// 🚪️ Whether the normal of `shell[face]` points out of the closed shell: a ray from the face along its normal crosses the other faces an even number of times.
pub fn points_outward(shell: &[&[Point]], face: usize) -> Option<bool> {
    let ring = shell[face];
    let normal = unit(newell(ring))?;
    let start = interior_point(ring, normal);
    let direction = unit([normal[0] + 0.000_137, normal[1] + 0.000_071, normal[2] + 0.000_093])?;
    let crossings = shell.iter().enumerate().filter(|(index, other)| *index != face && ray_hits(start, direction, other)).count();
    Some(crossings % 2 == 0)
}
