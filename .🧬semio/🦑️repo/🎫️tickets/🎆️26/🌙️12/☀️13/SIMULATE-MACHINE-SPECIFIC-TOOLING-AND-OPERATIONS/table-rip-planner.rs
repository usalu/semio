//! 🪵️ Fence-guided straight rip above a stationary cabinet-saw arbor.

type Bounds = [[f64; 3]; 2];

/// ⚙️ Installed upright rip blade, fence, riving knife, hood, and table throat.
#[derive(Clone, Copy, Debug)]
pub struct RipTool {
    pub radius: f64,
    pub kerf: f64,
    pub exposure: f64,
    pub maximum_cut_height: f64,
    pub fence_capacity: f64,
    pub max_travel: f64,
    pub minimum_strip: f64,
    pub knife_thickness: f64,
    pub knife_gap: f64,
    pub knife_length: f64,
    pub knife_height: f64,
    pub table_length: f64,
    pub table_width: f64,
    pub guard_clearance: f64,
    pub guard_thickness: f64,
    pub fence_thickness: f64,
    pub slot_length: f64,
    pub slot_width: f64,
    pub slot_clearance: f64,
}

/// 📏️ Stock-frame values for a positive X blade path as timber feeds past the arbor.
#[derive(Clone, Copy, Debug)]
pub struct RipPass {
    pub station: f64,
    pub fence: f64,
    pub feed: [f64; 2],
}

/// 🪚️ Swept fixture parts and the two certified rectangular remainders.
#[derive(Clone, Copy, Debug)]
pub struct RipPlan {
    pub pieces: [Bounds; 2],
    pub blade_centers: [[f64; 3]; 2],
    pub knife: Bounds,
    pub guard: [Bounds; 3],
    pub fence: Bounds,
    pub removed_volume: f64,
}

fn valid_bounds([min, max]: Bounds) -> bool {
    min.into_iter().chain(max).all(f64::is_finite)
        && (0..3).all(|axis| max[axis] > min[axis] && (max[axis] - min[axis]).is_finite())
}

fn intersects([a, b]: Bounds, [c, d]: Bounds, tolerance: f64) -> bool {
    (0..3).all(|axis| a[axis] <= d[axis] + tolerance && b[axis] >= c[axis] - tolerance)
}

/// 📦️ Certifies full feed, fence contact, table support, and actual tool clearance.
pub fn plan_rip(
    stock: Bounds,
    certified_timber: bool,
    tool: RipTool,
    pass: RipPass,
    occupied: &[Bounds],
    tolerance: f64,
) -> Option<RipPlan> {
    let [min, max] = stock;
    let RipPass { station, fence, feed: [start, end] } = pass;
    let RipTool { radius, kerf, exposure, maximum_cut_height, fence_capacity, max_travel,
        minimum_strip, knife_thickness, knife_gap, knife_length, knife_height, table_length, table_width, guard_clearance,
        guard_thickness, fence_thickness, slot_length, slot_width, slot_clearance } = tool;
    let dimensions = [radius, kerf, exposure, maximum_cut_height, fence_capacity, max_travel, minimum_strip,
        knife_thickness, knife_gap, knife_length, knife_height, table_length, table_width, guard_clearance, guard_thickness, fence_thickness,
        slot_length, slot_width, slot_clearance];
    if !certified_timber || !valid_bounds(stock) || !tolerance.is_finite() || tolerance <= 0.0
        || ![station, fence, start, end].into_iter().all(f64::is_finite)
        || dimensions.into_iter().any(|value| !value.is_finite() || value <= tolerance)
        || exposure >= radius || exposure > maximum_cut_height || exposure <= max[2] - min[2] + tolerance
        || max[1] - min[1] > fence_capacity || (fence - max[1]).abs() > tolerance
        || knife_thickness + 2.0 * tolerance >= kerf || end - start > max_travel
        || knife_height < max[2] - min[2] + tolerance || knife_height + tolerance >= exposure
        || table_length < max[0] - min[0] + end - start || table_width < max[1] - min[1] {
        return None;
    }

    let half_kerf = kerf * 0.5;
    let low = station - half_kerf;
    let high = station + half_kerf;
    let tooth_reach_at_bed = (exposure * (2.0 * radius - exposure)).sqrt();
    let knife_front = tooth_reach_at_bed + knife_gap;
    let knife_back = knife_front + knife_length;
    if ![low, high, tooth_reach_at_bed, knife_front, knife_back].into_iter().all(f64::is_finite)
        || low - min[1] < minimum_strip || max[1] - high < minimum_strip
        || slot_width < kerf + 2.0 * slot_clearance || slot_length < tooth_reach_at_bed + knife_back + 2.0 * slot_clearance
        || station - slot_width * 0.5 <= min[1] + tolerance || station + slot_width * 0.5 >= max[1] - tolerance
        || start + tooth_reach_at_bed > min[0] - tolerance || end - knife_back < max[0] + tolerance {
        return None;
    }

    let center_z = min[2] + exposure - radius;
    let knife = [[start - knife_back, station - knife_thickness * 0.5, min[2]],
                 [end - knife_front, station + knife_thickness * 0.5, min[2] + knife_height]];
    let left = low - guard_clearance;
    let right = high + guard_clearance;
    let bottom = max[2] + guard_clearance;
    let top = min[2] + exposure + guard_clearance;
    let near = start - tooth_reach_at_bed;
    let far = end + tooth_reach_at_bed;
    let guard = [
        [[near, left - guard_thickness, bottom], [far, left, top + guard_thickness]],
        [[near, right, bottom], [far, right + guard_thickness, top + guard_thickness]],
        [[near, left, top], [far, right, top + guard_thickness]],
    ];
    let fence = [[near, fence, min[2]], [far, fence + fence_thickness, bottom]];
    let fixtures = [knife, guard[0], guard[1], guard[2], fence];
    if !center_z.is_finite() || fixtures.into_iter().any(|bounds| !valid_bounds(bounds))
        || guard.into_iter().any(|bounds| intersects(bounds, fence, tolerance) || intersects(bounds, knife, tolerance)) {
        return None;
    }
    for &obstacle in occupied {
        if !valid_bounds(obstacle) || intersects(stock, obstacle, tolerance)
            || fixtures.into_iter().any(|bounds| intersects(bounds, obstacle, tolerance)) {
            return None;
        }
        let [a, b] = obstacle;
        if a[1] > high + tolerance || b[1] < low - tolerance {
            continue;
        }
        let dx = (start - b[0] - tolerance).max(a[0] - tolerance - end).max(0.0);
        let dz = (center_z - b[2] - tolerance).max(a[2] - tolerance - center_z).max(0.0);
        if dx.hypot(dz) <= radius {
            return None;
        }
    }

    let removed_volume = (max[0] - min[0]) * (high - low) * (max[2] - min[2]);
    if !removed_volume.is_finite() || removed_volume <= 0.0 {
        return None;
    }
    Some(RipPlan {
        pieces: [[min, [max[0], low, max[2]]], [[min[0], high, min[2]], max]],
        blade_centers: [[start, station, center_z], [end, station, center_z]],
        knife, guard, fence, removed_volume,
    })
}

