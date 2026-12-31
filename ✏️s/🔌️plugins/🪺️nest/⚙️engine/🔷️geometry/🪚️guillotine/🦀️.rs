//! 🪚️ Geometric rectangle splitting for guillotine placement.

use crate::shape::Aabb;

/// ✂️ What is left of `free` after `used` (grown by `gap`) is cut out with straight cuts.
pub fn split(free: Aabb, used: Aabb, gap: f64, out: &mut Vec<Aabb>) {
    if !free.near(&used, gap - 1e-9) {
        out.push(free);
        return;
    }
    let gap = gap + 2e-8;
    let (left, right) = (used.min[0] - gap, used.max[0] + gap);
    let (bottom, top) = (used.min[1] - gap, used.max[1] + gap);
    let middle = (free.min[0].max(left), free.max[0].min(right));
    let tall_rest = free.max[0] - right > free.max[1] - top;
    let pieces = [
        Aabb { min: free.min, max: [left, free.max[1]] },
        Aabb { min: [right, free.min[1]], max: [free.max[0], if tall_rest { free.max[1] } else { top.min(free.max[1]) }] },
        Aabb { min: [middle.0, free.min[1]], max: [if tall_rest { middle.1 } else { free.max[0] }, bottom] },
        Aabb { min: [middle.0, top], max: [if tall_rest { middle.1 } else { free.max[0] }, free.max[1]] },
    ];
    out.extend(pieces.into_iter().filter(|r| r.width() > 1e-6 && r.height() > 1e-6));
}
