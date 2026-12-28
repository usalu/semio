//! ✂️ Douglas-Peucker thinning on the grid; rings stay simple and apart from each other.

use super::overlay::{conflict, contains, double_area, Point};
use super::Refusal;

const MAX_PAIRS: usize = 20_000_000;

fn distance(a: Point, b: Point, point: Point) -> f64 {
    let (x, y) = ((b[0] - a[0]) as f64, (b[1] - a[1]) as f64);
    let (px, py) = ((point[0] - a[0]) as f64, (point[1] - a[1]) as f64);
    let along = if x == 0.0 && y == 0.0 { 0.0 } else { ((px * x + py * y) / (x * x + y * y)).clamp(0.0, 1.0) };
    (px - along * x).hypot(py - along * y)
}

/// 🔭️ The vertex farthest from the chord `from`–`to` among those between them, counting around a path of length `count`.
fn farthest(path: &[Point], from: usize, to: usize) -> Option<(usize, f64)> {
    let count = path.len();
    let span = (to + count - from - 1) % count;
    (1..=span).map(|step| (from + step) % count).map(|index| (index, distance(path[from], path[to], path[index]))).max_by(|left, right| left.1.total_cmp(&right.1))
}

fn refine(path: &[Point], from: usize, to: usize, tolerance: f64, keep: &mut [bool]) {
    let mut pending = vec![(from, to)];
    while let Some((from, to)) = pending.pop() {
        if let Some((index, _)) = farthest(path, from, to).filter(|(_, away)| *away > tolerance) {
            keep[index] = true;
            pending.push((from, index));
            pending.push((index, to));
        }
    }
}

fn kept(keep: &[bool]) -> Vec<usize> {
    (0..keep.len()).filter(|&index| keep[index]).collect()
}

/// 🧵️ The retained vertex indices of an open path, both ends among them.
pub(super) fn line(path: &[Point], tolerance: f64) -> Vec<usize> {
    let mut keep = vec![false; path.len()];
    if let Some(last) = path.len().checked_sub(1) {
        keep[0] = true;
        keep[last] = true;
        if last > 1 {
            refine(path, 0, last, tolerance, &mut keep);
        }
    }
    kept(&keep)
}

/// ⭕️ A first thinning of a ring that keeps at least three vertices.
fn ring(path: &[Point], tolerance: f64) -> Vec<bool> {
    let mut keep = vec![false; path.len()];
    if path.len() <= 3 {
        return vec![true; path.len()];
    }
    let opposite = (1..path.len()).max_by(|&left, &right| distance(path[0], path[0], path[left]).total_cmp(&distance(path[0], path[0], path[right]))).unwrap_or(1);
    keep[0] = true;
    keep[opposite] = true;
    refine(path, 0, opposite, tolerance, &mut keep);
    refine(path, opposite, 0, tolerance, &mut keep);
    if kept(&keep).len() < 3 {
        let third = [farthest(path, 0, opposite), farthest(path, opposite, 0)].into_iter().flatten().max_by(|left, right| left.1.total_cmp(&right.1));
        if let Some((index, _)) = third {
            keep[index] = true;
        }
    }
    keep
}

/// 🔷️ The retained indices of the outer ring and holes of one region, restoring vertices wherever thinning would make
/// rings cross, touch anew, turn over or leave a hole outside its outer ring.
pub(super) fn region(rings: &[Vec<Point>], tolerance: f64) -> Result<Vec<Vec<usize>>, Refusal> {
    let mut keep: Vec<Vec<bool>> = rings.iter().map(|path| ring(path, tolerance)).collect();
    let mut pairs = 0;
    loop {
        let indices: Vec<Vec<usize>> = keep.iter().map(|keep| kept(keep)).collect();
        let mut segments: Vec<(usize, usize, usize, Point, Point)> = indices.iter().enumerate().flat_map(|(at, indices)| (0..indices.len()).map(move |step| (at, indices[step], indices[(step + 1) % indices.len()]))).map(|(at, from, to)| (at, from, to, rings[at][from], rings[at][to])).collect();
        segments.sort_unstable_by_key(|segment| segment.3[0].min(segment.4[0]));
        let mut broken: Vec<(usize, usize, usize)> = Vec::new();
        for first in 0..segments.len() {
            let (ring, from, to, a, b) = segments[first];
            for second in &segments[first + 1..] {
                if second.3[0].min(second.4[0]) > a[0].max(b[0]) + 2 {
                    break;
                }
                pairs += 1;
                if pairs > MAX_PAIRS {
                    return Err(Refusal::TooComplex);
                }
                if conflict(a, b, second.3, second.4) {
                    broken.push((ring, from, to));
                    broken.push((second.0, second.1, second.2));
                }
            }
        }
        let shape = |at: usize| indices[at].iter().map(|&index| rings[at][index]).collect::<Vec<Point>>();
        let turned = (0..rings.len()).any(|at| double_area(&shape(at)).signum() != double_area(&rings[at]).signum());
        let outer = shape(0);
        let strayed = (1..rings.len()).any(|at| !contains(&outer, rings[at][indices[at][0]]) && contains(&rings[0], rings[at][indices[at][0]]));
        if turned || strayed {
            broken.extend(segments.iter().map(|segment| (segment.0, segment.1, segment.2)));
        }
        let mut restored = false;
        for (at, from, to) in broken {
            if let Some((index, _)) = farthest(&rings[at], from, to) {
                restored |= !keep[at][index];
                keep[at][index] = true;
            }
        }
        if !restored {
            return Ok(indices);
        }
    }
}
