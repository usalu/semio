//! 📍 Indexed vertices of an outline or one of its openings.

type Point = [f64; 2];

/// 🧭️ Looks up a boundary ring by its logical index, starting at the outline.
pub fn boundary_ring<'a>(outline: &'a [Point], holes: &'a [Vec<Point>], ring: usize) -> Option<&'a [Point]> {
    match ring.checked_sub(1) {
        Some(index) => holes.get(index).map(Vec::as_slice),
        None => Some(outline),
    }
}

/// 🔗️ Locates a vertex together with its adjacent boundary endpoints in winding order.
pub fn boundary_vertex_neighbors(points: &[Point], vertex: usize) -> Option<[Point; 3]> {
    if points.len() < 3 {
        return None;
    }
    let current = *points.get(vertex)?;
    let previous = if vertex == 0 { points.len() - 1 } else { vertex - 1 };
    let next = if vertex == points.len() - 1 { 0 } else { vertex + 1 };
    Some([points[previous], current, points[next]])
}

/// 🕳️ Verifies an insertion or deletion against the opening count and the two surrounding rings.
pub fn opening_loop_slot_matches(
    holes: &[Vec<Point>],
    index: usize,
    count: usize,
    removed: Option<&[Point]>,
    [previous, next]: [Option<&[Point]>; 2],
) -> bool {
    if holes.len() != count || index > count {
        return false;
    }
    let ring = |slot| holes.get(slot).map(Vec::as_slice);
    if removed.is_some() && ring(index) != removed {
        return false;
    }
    let preceding = index.checked_sub(1).and_then(ring);
    let following = index.checked_add(usize::from(removed.is_some())).and_then(ring);
    preceding == previous && following == next
}

/// 📌️ Tests a cyclic vertex insertion or deletion against the two vertices adjacent to its slot.
pub fn boundary_vertex_slot_matches(
    points: &[Point],
    index: usize,
    count: usize,
    removed: Option<Point>,
    [previous, next]: [Point; 2],
) -> bool {
    if points.len() != count || count < 3 || index > count {
        return false;
    }
    if let Some(point) = removed {
        if count == 3 || points.get(index) != Some(&point) {
            return false;
        }
    }
    let previous_index = index.checked_sub(1).unwrap_or(count - 1);
    let next_index = (index + usize::from(removed.is_some())) % count;
    points[previous_index] == previous && points[next_index] == next
}
