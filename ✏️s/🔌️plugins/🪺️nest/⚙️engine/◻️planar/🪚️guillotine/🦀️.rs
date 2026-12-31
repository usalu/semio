//! 🪚️ Guillotine placement: free rectangles of each sheet, best short side fit, full straight cuts.

use crate::compiled::Model;
use crate::construct::{reach, signs};
use crate::shape::Aabb;
use crate::world::{Placed, World};

use semio_s_plugin_nest_geometry::guillotine::split;

/// 🆓️ Free rectangles of a sheet given everything already on it.
pub fn free_rectangles(model: &Model, world: &World, sheet: usize) -> Vec<Aabb> {
    let stock = world.sheets[sheet].id.stock as usize;
    let mut free = vec![model.stock[stock].inner];
    for item in &world.items {
        if let Some(placed) = item.place.as_ref().filter(|p| p.sheet == sheet) {
            let part = item.instance.part as usize;
            let used = placed.bounds();
            let mut next = Vec::with_capacity(free.len() + 3);
            for rectangle in free {
                split(rectangle, used, model.gap(part, part), &mut next);
            }
            free = next;
        }
    }
    free
}

/// 🔎️ Best free rectangle and orientation for an item, keeping the sheet guillotine separable.
pub fn find(model: &Model, world: &World, sheet: usize, item: usize, free: &[Aabb]) -> Option<([f64; 2], Placed)> {
    let part = world.items[item].instance.part as usize;
    let stock = world.sheets[sheet].id.stock as usize;
    let sign = signs(model.problem.rules.corner);
    let boxes: Vec<Aabb> = world.items.iter().filter_map(|i| i.place.as_ref().filter(|p| p.sheet == sheet).map(Placed::bounds)).collect();
    let mut choices = Vec::new();
    for rectangle in free {
        for shape in &model.parts[part].orientations[stock] {
            let spare = [rectangle.width() - shape.bounds.width(), rectangle.height() - shape.bounds.height()];
            if spare[0] < -1e-7 || spare[1] < -1e-7 {
                continue;
            }
            let at = [
                if sign[0] > 0.0 { rectangle.min[0] - shape.bounds.min[0] } else { rectangle.max[0] - shape.bounds.max[0] },
                if sign[1] > 0.0 { rectangle.min[1] - shape.bounds.min[1] } else { rectangle.max[1] - shape.bounds.max[1] },
            ];
            let far = reach(model, stock, &shape.bounds.at(at));
            choices.push(([spare[0].min(spare[1]), far[0], far[1]], Placed { sheet, at, shape: shape.clone() }));
        }
    }
    choices.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]).then(a.0[1].total_cmp(&b.0[1])).then(a.0[2].total_cmp(&b.0[2])));
    choices.into_iter().find_map(|(key, placed)| {
        if !world.fits(model, sheet, item, &placed.shape, placed.at) {
            return None;
        }
        let mut all = boxes.clone();
        all.push(placed.bounds());
        separable(&all).then_some(([key[1], key[2]], placed))
    })
}

/// ✂️ Whether the boxes can be separated by full cuts: sorted by their near edge, the first gap splits them.
pub fn separable(boxes: &[Aabb]) -> bool {
    if boxes.len() < 2 {
        return true;
    }
    for axis in [0, 1] {
        let mut order = boxes.to_vec();
        order.sort_by(|a, b| a.min[axis].total_cmp(&b.min[axis]));
        let mut reach = f64::NEG_INFINITY;
        for i in 0..order.len() - 1 {
            reach = reach.max(order[i].max[axis]);
            if reach <= order[i + 1].min[axis] + 1e-6 {
                return separable(&order[..=i]) && separable(&order[i + 1..]);
            }
        }
    }
    false
}
