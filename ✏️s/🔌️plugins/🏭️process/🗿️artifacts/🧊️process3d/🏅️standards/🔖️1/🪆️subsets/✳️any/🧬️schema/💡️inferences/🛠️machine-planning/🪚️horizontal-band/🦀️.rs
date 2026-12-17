//! 🪚️ Certified square crosscut with a descending horizontal band.

#[derive(Clone, Copy, Debug)]
pub struct MetalBandsawSettings {
    pub kerf: f64,
    pub blade_width: f64,
    pub throat_depth: f64,
    pub max_cut_height: f64,
    pub minimum_clamp_length: f64,
    pub minimum_offcut_length: f64,
    pub approach_clearance: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct MetalBandsawCut {
    pub station: f64,
    pub approach: [f64; 3],
    pub contact: [f64; 3],
    pub finish: [f64; 3],
}

#[derive(Clone, Copy, Debug)]
pub struct MetalBandsawPlan {
    pub pieces: [[[f64; 3]; 2]; 2],
    pub swept_bounds: [[f64; 3]; 2],
    pub approach_travel: f64,
    pub cutting_travel: f64,
    pub removed_volume: f64,
}

/// 📐️ Plans a min-X clamped cut on a certified aligned mild-steel box.
pub fn plan_metal_bandsaw(
    [min, max]: [[f64; 3]; 2], certified_mild_steel_box: bool,
    settings: MetalBandsawSettings, cut: MetalBandsawCut, occupied: &[[[f64; 3]; 2]],
    tolerance: f64,
) -> Option<MetalBandsawPlan> {
    let MetalBandsawSettings { kerf, blade_width, throat_depth, max_cut_height, minimum_clamp_length, minimum_offcut_length, approach_clearance } = settings;
    let MetalBandsawCut { station, approach, contact, finish } = cut;
    if !certified_mild_steel_box || !tolerance.is_finite() || tolerance <= 0.0
        || ![kerf, blade_width, throat_depth, max_cut_height, minimum_clamp_length, minimum_offcut_length, approach_clearance].into_iter().all(|v| v.is_finite() && v > 0.0)
        || !station.is_finite() || !min.into_iter().chain(max).chain(approach).chain(contact).chain(finish).all(f64::is_finite)
        || (0..3).any(|i| max[i] <= min[i] || !(max[i] - min[i]).is_finite())
        || max[1] - min[1] > throat_depth || max[2] - min[2] > max_cut_height {
        return None;
    }
    let left = station - kerf / 2.0;
    let right = station + kerf / 2.0;
    let near = |a: f64, b: f64| (a - b).abs() <= tolerance;
    if !left.is_finite() || !right.is_finite() || left <= min[0] || right >= max[0]
        || right <= left || !(approach[2] - max[2]).is_finite()
        || left - min[0] < minimum_clamp_length || max[0] - right < minimum_offcut_length
        || ![approach[0], contact[0], finish[0]].into_iter().all(|x| near(x, station))
        || !near(approach[1], contact[1]) || !near(contact[1], finish[1])
        || contact[1] < min[1] || contact[1] > max[1]
        || !near(contact[2], max[2]) || !near(finish[2], min[2])
        || approach[2] - max[2] + tolerance < approach_clearance {
        return None;
    }
    let blade_top = approach[2] + blade_width;
    if !blade_top.is_finite() || blade_top <= approach[2] { return None; }
    let swept_bounds = [[left, min[1], min[2]], [right, max[1], blade_top]];
    if occupied.iter().any(|[lo, hi]| {
        !lo.iter().chain(hi).copied().all(f64::is_finite)
            || (0..3).any(|i| lo[i] >= hi[i])
            || (0..3).all(|i| lo[i] <= swept_bounds[1][i] + tolerance && hi[i] >= swept_bounds[0][i] - tolerance)
    }) { return None; }
    let removed_volume = kerf * (max[1] - min[1]) * (max[2] - min[2]);
    if !removed_volume.is_finite() || removed_volume <= 0.0 { return None; }
    Some(MetalBandsawPlan {
        pieces: [[min, [left, max[1], max[2]]], [[right, min[1], min[2]], max]],
        swept_bounds,
        approach_travel: approach[2] - max[2], cutting_travel: max[2] - min[2], removed_volume,
    })
}
