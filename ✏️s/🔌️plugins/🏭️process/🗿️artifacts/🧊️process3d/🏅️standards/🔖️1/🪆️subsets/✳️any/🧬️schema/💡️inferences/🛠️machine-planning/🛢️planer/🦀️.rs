//! 🪵️ Drum cutter and workholding planning for unlike upper and lower planer installations.

type Bounds = [[f64; 3]; 2];

/// ⚙️ Installed cutter block shared by the two machine families.
#[derive(Clone, Copy, Debug)]
pub struct PlanerDrum {
    pub radius: f64,
    pub width: f64,
    pub depth: f64,
    pub travel: f64,
    pub remaining_web: f64,
    pub maximum_depth: f64,
    pub axis_x: f64,
    pub bed_half_width: f64,
}

/// 🛠️ Mechanically different thicknesser rollers and jointer tables.
#[derive(Clone, Copy, Debug)]
pub enum PlanerFixture {
    Thicknesser {
        base_support: f64, roller_offsets: [f64; 2], roller_radius: f64,
        roller_width: f64, roller_travel: f64, hood_clearance: f64,
        hood_height: f64, hood_width: f64, hood_length: f64,
    },
    Jointer {
        table_clearance: f64, table_lengths: [f64; 2], minimum_support: f64,
        fence_x: f64, fence_thickness: f64, fence_height: f64,
        guard_overhang: f64, guard_height: f64, guard_length: f64,
    },
}

/// 📏️ One planar remainder and individually addressable cutter and fixture sweeps.
#[derive(Debug)]
pub struct PlanerPlan {
    stock: Bounds,
    pub remainder: Bounds,
    pub axis: [[f64; 3]; 2],
    pub cutter: Bounds,
    pub fixture: Vec<Bounds>,
    pub finished_z: f64,
    pub removed_volume: f64,
}

impl PlanerPlan {
    /// 📦️ Returns the certified blank before the drum pass.
    pub fn stock_bounds(&self) -> Bounds { self.stock }
}

fn positive(lengths: &[f64], tolerance: f64) -> bool {
    lengths.iter().all(|length| length.is_finite() && *length > tolerance)
}

fn valid_bounds([min, max]: Bounds, tolerance: f64) -> bool {
    min.into_iter().zip(max).all(|(a, b)| a.is_finite() && b.is_finite() && positive(&[b - a], tolerance))
}

fn intersects([a, b]: Bounds, [c, d]: Bounds, tolerance: f64) -> bool {
    (0..3).all(|axis| a[axis] <= d[axis] + tolerance && b[axis] >= c[axis] - tolerance)
}

fn supports([near, far]: [f64; 2], mut intervals: [[f64; 2]; 2], tolerance: f64) -> bool {
    intervals.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut support_end = near;
    for [from, to] in intervals {
        if to < support_end - tolerance { continue; }
        if from > support_end + tolerance { return false; }
        support_end = support_end.max(to);
        if support_end >= far - tolerance { return true; }
    }
    false
}

/// 🚧️ Certifies full cross-width engagement, continuous stock support and a clear powered pass.
pub fn plan_drum_surface(
    stock: Bounds, certified_timber: bool, drum: PlanerDrum, fixture: PlanerFixture,
    [start, end]: [f64; 2], occupied: &[Bounds], tolerance: f64,
) -> Option<PlanerPlan> {
    let [min, max] = stock;
    let PlanerDrum { radius, width, depth, travel, remaining_web, maximum_depth, axis_x, bed_half_width } = drum;
    let usable_half_width = (width * 0.5).min(bed_half_width);
    if !certified_timber || !tolerance.is_finite() || tolerance <= 0.0 || !valid_bounds(stock, tolerance)
        || ![start, end, axis_x].into_iter().all(f64::is_finite)
        || !positive(&[radius, width, depth, travel, remaining_web, maximum_depth, bed_half_width], tolerance)
        || depth >= radius || depth > maximum_depth || max[2] - min[2] < depth + remaining_web || end - start > travel
        || min[0] < axis_x - usable_half_width || max[0] > axis_x + usable_half_width {
        return None;
    }
    let chord = (depth * (2.0 * radius - depth)).sqrt();
    let [near, far] = [min[1] - chord, max[1] + chord];
    if ![near, far].into_iter().all(f64::is_finite) || start > near - tolerance || end < far + tolerance {
        return None;
    }
    let top = matches!(fixture, PlanerFixture::Thicknesser { .. });
    let (finished_z, center_z, remainder) = if top {
        let surface = max[2] - depth;
        (surface, surface + radius, [min, [max[0], max[1], surface]])
    } else {
        let surface = min[2] + depth;
        (surface, surface - radius, [[min[0], min[1], surface], max])
    };
    let sweep = |[a, b]: [f64; 2], [c, d]: [f64; 2], [e, f]: [f64; 2]| [[a, start + c, e], [b, end + d, f]];
    let across = |half| [axis_x - half, axis_x + half];
    let cutter = sweep(across(width * 0.5), [-radius, radius], [center_z - radius, center_z + radius]);

    let fixtures = match fixture {
        PlanerFixture::Thicknesser { base_support, roller_offsets: [back, front], roller_radius, roller_width,
            roller_travel, hood_clearance, hood_height, hood_width, hood_length } => {
            if !positive(&[base_support, roller_radius, roller_width, roller_travel, hood_clearance,
                    hood_height, hood_width, hood_length], tolerance)
                || !back.is_finite() || !front.is_finite() || back >= 0.0 || front <= 0.0 || depth > roller_travel
                || base_support < (-back).max(front) + roller_radius
                || min[0] < axis_x - roller_width * 0.5 || max[0] > axis_x + roller_width * 0.5
                || !supports([near, far], [[min[1] - back, max[1] - back], [min[1] - front, max[1] - front]], tolerance)
                || hood_height < center_z + radius - max[2] || hood_width <= width.max(roller_width) || hood_length < 2.0 * radius {
                return None;
            }
            let roller = |y, z| sweep(across(roller_width * 0.5), [y - roller_radius, y + roller_radius], [z, z + 2.0 * roller_radius]);
            let [left, right] = across(hood_width * 0.5);
            let [inner_left, inner_right] = across(width.max(roller_width) * 0.5);
            let rim = [max[2] + hood_clearance, max[2] + hood_height + hood_clearance];
            let hood = [-hood_length * 0.5, hood_length * 0.5];
            vec![roller(back, finished_z), roller(front, max[2]),
                sweep([left, inner_left], hood, rim), sweep([inner_right, right], hood, rim),
                sweep([left, right], hood, [max[2] + hood_height, max[2] + hood_height + hood_clearance]),
                sweep(across(bed_half_width), [-base_support, base_support], [min[2] - 0.008, min[2]])]
        }
        PlanerFixture::Jointer { table_clearance, table_lengths: [back, front], minimum_support, fence_x,
            fence_thickness, fence_height, guard_overhang, guard_height, guard_length } => {
            let table_thickness = 0.008;
            let spindle_clearance = (radius - depth - table_thickness).max(0.0);
            let throat = (radius * radius - spindle_clearance * spindle_clearance).sqrt();
            let [left, right] = across(width * 0.5);
            if !positive(&[table_clearance, back, front, minimum_support, fence_thickness, fence_height, guard_overhang,
                    guard_height, guard_length], tolerance)
                || !fence_x.is_finite() || (fence_x - max[0]).abs() > tolerance || table_clearance <= throat + tolerance
                || fence_x + fence_thickness < right
                || back.min(front) - table_clearance < minimum_support || guard_length < 2.0 * radius
                || !supports([near, far], [
                    [min[1] + minimum_support - front, max[1] - minimum_support - table_clearance],
                    [min[1] + minimum_support + table_clearance, max[1] - minimum_support + back],
                ], tolerance) {
                return None;
            }
            let guard = [-guard_length * 0.5, guard_length * 0.5];
            let rise = [min[2], finished_z + guard_height];
            vec![
                sweep([fence_x, fence_x + fence_thickness], [-back, front], [min[2], max[2] + fence_height]),
                sweep([left - guard_overhang, min[0]], guard, rise),
                sweep(across(bed_half_width), [-back, -table_clearance], [finished_z - table_thickness, finished_z]),
                sweep(across(bed_half_width), [table_clearance, front], [min[2] - table_thickness, min[2]]),
            ]
        }
    };
    let envelopes = std::iter::once(cutter).chain(fixtures.iter().copied());
    if envelopes.clone().any(|bounds| !valid_bounds(bounds, tolerance))
        || occupied.iter().any(|&piece| !valid_bounds(piece, tolerance)
            || envelopes.clone().any(|part| intersects(part, piece, tolerance))) {
        return None;
    }
    let removed_volume = (max[0] - min[0]) * (max[1] - min[1]) * depth;
    if !removed_volume.is_finite() || removed_volume <= 0.0 {
        return None;
    }
    Some(PlanerPlan { stock, remainder, axis: [[axis_x, start, center_z], [axis_x, end, center_z]],
        cutter, fixture: fixtures, finished_z, removed_volume })
}

