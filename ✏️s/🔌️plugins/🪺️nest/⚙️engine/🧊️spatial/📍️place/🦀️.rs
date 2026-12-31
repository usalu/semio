//! 📍️ Where a part goes: extreme points of maximal spaces for box loads, lowest voxel drop for
//! everything else.

use crate::load::{Context, Load, Room};
use crate::math::V3;
use crate::shape::EPS;
use crate::rules::Body;
use semio_s_plugin_nest_foundation::{InstanceId, StockId};

/// 🏅️ Lexicographic merit of a position, smaller first.
pub type Merit = [f64; 4];

/// 📌️ A position that passed every check.
#[derive(Clone, Debug)]
pub struct Spot {
    pub merit: Merit,
    pub body: Body,
    pub rests: Vec<(usize, f64)>,
}

/// 🧭️ Preferences of one search lane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Taste {
    pub rule: u8,
    pub ceiling: f64,
}

fn better(a: &Merit, b: &Merit) -> bool {
    a.iter().zip(b).find(|(x, y)| (*x - *y).abs() > EPS).is_some_and(|(x, y)| x < y)
}

fn merit(context: &Context, stock: StockId, rule: u8, min: V3, size: V3, residual: f64) -> Merit {
    let side = context.model.problem.containers[stock.stock as usize].loading_side;
    let (axis, sign) = side.direction();
    let room = &context.model.bins[stock.stock as usize].interior;
    let off_centre = || {
        let c = room.centre();
        (min[0] + size[0] * 0.5 - c[0]).abs() + (min[1] + size[1] * 0.5 - c[1]).abs()
    };
    if axis != 2 {
        let depth = if sign > 0.0 { min[axis] - room.min[axis] } else { room.max[axis] - min[axis] - size[axis] };
        return [depth, min[2], min[1 - axis], size[axis]];
    }
    if context.model.problem.rules.balance.is_some() {
        return [min[2] + size[2], min[2], off_centre(), min[0]];
    }
    match rule % 4 {
        0 => [min[2] + size[2], min[2], min[1], min[0]],
        1 => [min[2], min[0], min[1], size[2]],
        2 => [min[0], min[2], min[1], size[0]],
        _ => [min[2], residual, min[1], min[0]],
    }
}

/// 📌️ Improves `best` by the admissible positions of `instance` in `stock` over the given orientations.
pub fn best_spot(context: &Context, load: &mut Load, instance: InstanceId, stock: StockId, orientations: &[usize], taste: Taste, best: &mut Option<Spot>) {
    load.room(context, stock);
    if context.boxes {
        box_spot(context, load, instance, stock, orientations, taste, best);
    } else {
        grid_spot(context, load, instance, stock, orientations, taste, best);
    }
}

fn fit_far(min: f64, max: f64, size: f64) -> Option<f64> {
    if !min.is_finite() || !max.is_finite() || !size.is_finite() || size < 0.0 { return None; }
    let far = max - size;
    if !far.is_finite() || min - far > EPS { return None; }
    Some(far.max(min))
}

fn support_anchor(min: V3, far: [f64; 2], under: V3) -> V3 {
    [under[0].clamp(min[0], far[0]), under[1].clamp(min[1], far[1]), min[2]]
}

fn box_spot(context: &Context, load: &Load, instance: InstanceId, stock: StockId, orientations: &[usize], taste: Taste, best: &mut Option<Spot>) {
    let Some(Room::Spaces(spaces)) = load.rooms.get(&stock) else { return };
    let gravity = context.model.problem.rules.gravity;
    let min_support = context.model.problem.rules.min_support;
    let corners = context.model.problem.rules.balance.is_some();
    let mut positions: Vec<V3> = Vec::new();
    for &o in orientations {
        let orientation = &context.model.orientations[instance.part as usize][o];
        let local = orientation.bounds;
        let size = local.size();
        let inflated = size.map(|v| v + context.gap);
        for space in &spaces.free {
            let room = space.size();
            let (Some(x), Some(y), Some(_)) = (fit_far(space.min[0], space.max[0], inflated[0]), fit_far(space.min[1], space.max[1], inflated[1]), fit_far(space.min[2], space.max[2], inflated[2])) else { continue };
            let residual = (room[0] - inflated[0]).min(room[1] - inflated[1]);
            let far = [x, y];
            positions.clear();
            positions.push(space.min);
            if corners {
                positions.extend([[far[0], space.min[1], space.min[2]], [space.min[0], far[1], space.min[2]], [far[0], far[1], space.min[2]]]);
            }
            if gravity && min_support > 0.0 && space.min[2] > spaces.bounds().min[2] + EPS {
                for b in load.bodies.iter().filter(|b| b.stock == stock) {
                    let under = b.bounds();
                    let top = under.max[2] + context.gap;
                    if (top - space.min[2]).abs() < EPS && under.min[0] < space.max[0] && space.min[0] < under.max[0] && under.min[1] < space.max[1] && space.min[1] < under.max[1] {
                        positions.push(support_anchor(space.min, far, under.min));
                    }
                }
            }
            for &at in &positions {
                let merit = merit(context, stock, taste.rule, at, size, residual);
                if best.as_ref().is_some_and(|b| !better(&merit, &b.merit)) {
                    continue;
                }
                let position = [at[0] - local.min[0], at[1] - local.min[1], at[2] - local.min[2]];
                let body = Body { instance, stock, rotation: orientation.rotation, position, solid: context.solid(instance.part, o).clone() };
                if let Some(rests) = load.admit(context, &body, taste.ceiling) {
                    *best = Some(Spot { merit, body, rests });
                }
            }
        }
    }
}

fn grid_spot(context: &Context, load: &Load, instance: InstanceId, stock: StockId, orientations: &[usize], taste: Taste, best: &mut Option<Spot>) {
    let Some(Room::Grid(grid)) = load.rooms.get(&stock) else { return };
    let interior = context.model.bins[stock.stock as usize].interior;
    let h = grid.h;
    for &o in orientations {
        let orientation = &context.model.orientations[instance.part as usize][o];
        let local = orientation.bounds;
        let size = local.size();
        let mask = context.mask(instance.part, o, h, true);
        let inflate = local.min[0] - mask.origin[0];
        let range = |axis: usize| {
            let first = ((interior.min[axis] - grid.origin[axis] - inflate) / h - EPS).ceil().max(0.0) as i64;
            let last = ((interior.max[axis] - size[axis] - grid.origin[axis] - inflate) / h + EPS).floor() as i64;
            (first, last)
        };
        let ((x0, x1), (y0, y1), (z0, z1)) = (range(0), range(1), range(2));
        if x1 < x0 || y1 < y0 || z1 < z0 {
            continue;
        }
        let world = |i: i64, j: i64, k: i64| [grid.origin[0] + i as f64 * h - mask.origin[0], grid.origin[1] + j as f64 * h - mask.origin[1], grid.origin[2] + k as f64 * h - mask.origin[2]];
        let stride = (mask.nx.min(mask.ny) as i64 / 4).max(1);
        let mut found: Option<(Merit, i64, i64)> = None;
        let axis_is_top = context.model.problem.containers[stock.stock as usize].loading_side.direction().0 == 2;
        let consider = |i: i64, j: i64, found: &mut Option<(Merit, i64, i64)>, best: &mut Option<Spot>| {
            let highest = match best.as_ref() {
                Some(b) if axis_is_top => (((b.body.bounds().max[2] - size[2] - grid.origin[2] - inflate) / h).ceil() as i64).clamp(z0, z1),
                _ => z1,
            };
            let Some(k) = grid.drop_level(&mask, i, j, z0, highest) else { return };
            let position = world(i, j, k);
            let min = crate::math::add(local.min, position);
            let merit = merit(context, stock, taste.rule, min, size, 0.0);
            if found.as_ref().is_some_and(|f| !better(&merit, &f.0)) || best.as_ref().is_some_and(|b| !better(&merit, &b.merit)) {
                return;
            }
            let body = Body { instance, stock, rotation: orientation.rotation, position, solid: context.solid(instance.part, o).clone() };
            let body = settle(context, load, body);
            if let Some(rests) = load.admit(context, &body, taste.ceiling) {
                *found = Some((merit, i, j));
                *best = Some(Spot { merit, body, rests });
            }
        };
        let mut j = y0;
        while j <= y1 {
            let mut i = x0;
            while i <= x1 {
                consider(i, j, &mut found, best);
                i = if i < x1 { (i + stride).min(x1) } else { x1 + 1 };
            }
            j = if j < y1 { (j + stride).min(y1) } else { y1 + 1 };
        }
        if let (Some((_, ci, cj)), true) = (found, stride > 1) {
            for j in (cj - stride + 1).max(y0)..=(cj + stride - 1).min(y1) {
                for i in (ci - stride + 1).max(x0)..=(ci + stride - 1).min(x1) {
                    consider(i, j, &mut found, best);
                }
            }
        }
    }
}

/// ⬇️ Under gravity with a support rule, drops a voxel placed body onto real contact.
fn settle(context: &Context, load: &Load, body: Body) -> Body {
    let rules = &context.model.problem.rules;
    if !rules.gravity || rules.min_support <= 0.0 {
        return body;
    }
    let reach = 2.0 * context.cell(body.stock.stock, load.resolution) + context.gap;
    slide(context, load, body, 2, -1.0, reach, crate::rules::CONTACT * 0.5)
}

/// 🧲️ Moves a valid body along an axis while it stays clear, by halving steps.
pub fn slide(context: &Context, load: &Load, mut body: Body, axis: usize, sign: f64, reach: f64, precision: f64) -> Body {
    let mut step = reach;
    let mut travelled = 0.0;
    while step >= precision && travelled < 4.0 * reach {
        let mut moved = body.clone();
        moved.position[axis] += sign * step;
        if load.free_of_clashes(context, &moved) {
            body = moved;
            travelled += step;
        } else {
            step *= 0.5;
        }
    }
    body
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
