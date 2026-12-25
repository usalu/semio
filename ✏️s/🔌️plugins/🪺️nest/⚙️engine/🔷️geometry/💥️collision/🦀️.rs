//! 💥️ Exact, fail-fast collision tests and the smooth overlap measure the search minimises. Levels:
//! sheet grid, part boxes, inscribed discs, edge run boxes, edges.

use crate::compiled::{Oriented, Stock, PLAY};
use crate::problem::Point;
use crate::shape::{Aabb, Polygon};

#[inline]
fn polygons_collide(a: &Polygon, b: &Polygon, shift: Point, gap: f64) -> bool {
    if a.edges_near(b, shift, gap) {
        return true;
    }
    let inside_a = b.from.first().is_some_and(|p| a.contains([p[0] + shift[0], p[1] + shift[1]]));
    inside_a || a.from.first().is_some_and(|p| b.contains([p[0] - shift[0], p[1] - shift[1]]))
}

/// 💥️ Whether two placed parts are closer than `gap` or one lies in the other's material.
#[inline]
pub fn collide(a: &Oriented, at: Point, b: &Oriented, bt: Point, gap: f64) -> bool {
    #[cfg(feature = "sabotage")]
    let gap = gap - sabotage::WIDENING.get();
    let shift = [bt[0] - at[0], bt[1] - at[1]];
    if !a.bounds.near(&b.bounds.at(shift), gap) {
        return false;
    }
    for p in a.poles.iter().take(4) {
        for q in b.poles.iter().take(4) {
            let (dx, dy) = (q.centre[0] + shift[0] - p.centre[0], q.centre[1] + shift[1] - p.centre[1]);
            let reach = p.radius + q.radius;
            if dx * dx + dy * dy < reach * reach {
                return true;
            }
        }
    }
    polygons_collide(&a.polygon, &b.polygon, shift, gap)
}

/// ✅️ Whether a part placed at `t` stays on the usable sheet and clear of every obstacle it must avoid.
#[inline]
pub fn on_stock(shape: &Oriented, t: Point, stock: &Stock, minimum_grade: Option<u32>, slack: f64) -> bool {
    let bounds = shape.bounds.at(t);
    let inner = &stock.inner;
    let edge = slack - PLAY;
    if bounds.min[0] < inner.min[0] + edge || bounds.min[1] < inner.min[1] + edge || bounds.max[0] > inner.max[0] - edge || bounds.max[1] > inner.max[1] - edge {
        return false;
    }
    if let Some(border) = &stock.border {
        let inside = shape.polygon.from.first().is_some_and(|p| border.contains([p[0] + t[0], p[1] + t[1]]));
        if !inside || shape.polygon.edges_near(border, [-t[0], -t[1]], stock.border_clearance + slack) {
            return false;
        }
    }
    stock.obstacles.iter().all(|obstacle| {
        !obstacle.blocks(minimum_grade) || !bounds.near(&obstacle.polygon.aabb(), obstacle.clearance + slack) || !polygons_collide(&shape.polygon, &obstacle.polygon, [-t[0], -t[1]], obstacle.clearance + slack)
    })
}

/// 🫧️ Largest discs per part the overlap measure looks at.
const MEASURED: usize = 12;

/// 📐️ Smooth, positive measure of how deeply two parts interpenetrate, from their discs alone, and
/// whether discs overlap (which proves a collision). Stops summing once the value exceeds `limit`.
/// The root of the penetration sum follows Gardeyn and Wauters, arXiv 2509.13329.
#[inline]
pub fn surrogate(a: &Oriented, at: Point, b: &Oriented, bt: Point, gap: f64, limit: f64) -> (f64, bool) {
    let shift = [bt[0] - at[0], bt[1] - at[1]];
    let size = |s: &Oriented| (s.bounds.width() * s.bounds.height()).sqrt();
    let (sa, sb) = (size(a), size(b));
    let soft = 0.01 * sa.max(sb);
    let scale = (sa * sb).sqrt();
    let stop = (limit / scale) * (limit / scale);
    let mut total = soft * soft;
    let mut certain = false;
    for p in a.poles.iter().take(MEASURED) {
        for q in b.poles.iter().take(MEASURED) {
            let (dx, dy) = (q.centre[0] + shift[0] - p.centre[0], q.centre[1] + shift[1] - p.centre[1]);
            let reach = p.radius + q.radius;
            let squared = dx * dx + dy * dy;
            certain |= squared < reach * reach;
            let depth = reach + gap - squared.sqrt();
            let decayed = if depth >= soft { depth } else { soft * soft / (2.0 * soft - depth) };
            total += decayed * p.radius.min(q.radius);
        }
        if certain && total > stop {
            break;
        }
    }
    (total.sqrt() * scale, certain)
}

/// 📐️ The full overlap measure of two colliding parts.
#[inline]
pub fn overlap(a: &Oriented, at: Point, b: &Oriented, bt: Point, gap: f64) -> f64 {
    surrogate(a, at, b, bt, gap, f64::INFINITY).0
}

/// 📐️ Positive measure of how far a part leaves the usable sheet.
#[inline]
pub fn overflow(shape: &Oriented, t: Point, stock: &Stock, minimum_grade: Option<u32>) -> f64 {
    let bounds = shape.bounds.at(t);
    let area = bounds.width() * bounds.height();
    let common = |other: &Aabb| (bounds.max[0].min(other.max[0]) - bounds.min[0].max(other.min[0])).max(0.0) * (bounds.max[1].min(other.max[1]) - bounds.min[1].max(other.min[1])).max(0.0);
    let mut outside = area - common(&stock.inner) + 1e-4 * area;
    if let Some(border) = &stock.border {
        outside += shape.poles.iter().filter(|p| !border.contains([p.centre[0] + t[0], p.centre[1] + t[1]])).map(|p| p.radius * p.radius).sum::<f64>() + 0.05 * area;
    }
    for obstacle in &stock.obstacles {
        if obstacle.blocks(minimum_grade) {
            outside += common(&obstacle.polygon.aabb());
        }
    }
    2.0 * outside.sqrt() * area.sqrt()
}

/// 🧨️ Lets tests break the fast predicate on purpose.
#[cfg(feature = "sabotage")]
pub mod sabotage {
    thread_local! {
        pub static WIDENING: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) };
    }
}
