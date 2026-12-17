//! 💧️ Plans a calibrated two-cycle abrasive pierce with a submerged catch bed.
pub type Point = [f64; 3];
pub type Bounds = [Point; 2];

#[derive(Clone, Copy, Debug)]
pub struct Nozzle {
    pub entry_radius: f64,
    pub exit_radius: f64,
    pub rated_thickness: f64,
    pub nozzle_diameter: f64,
    pub standoff: f64,
    pub max_standoff: f64,
    pub approach: f64,
    pub body_radius: f64,
    pub body_height: f64,
    pub prime_pressure: f64,
    pub pierce_pressure: f64,
    pub max_pressure: f64,
    pub prime_seconds: f64,
    pub pierce_seconds: f64,
    pub breakthrough_rate: f64,
    pub max_stationary_seconds: f64,
    pub bed_width: f64,
    pub bed_depth: f64,
    pub catch_clearance: f64,
    pub min_water_depth: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Witness {
    pub bed: Bounds,
    pub catcher: Bounds,
    pub left_support: Bounds,
    pub right_support: Bounds,
    pub water_level: f64,
    pub caught: bool,
    pub abrasive_ready: bool,
    pub breakthrough_observed: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Cycle {
    pub pressure: f64,
    pub seconds: f64,
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub centers: [Point; 2],
    pub radii: [f64; 2],
    pub nozzle_path: [Point; 3],
    pub swept_head: Bounds,
    pub discharge: Bounds,
    pub cycles: [Cycle; 2],
    pub removed: f64,
}

const EPS: f64 = 1e-10;

fn valid([lo, hi]: Bounds) -> bool {
    lo.into_iter().zip(hi).all(|(a, b)| a.is_finite() && b.is_finite() && a < b)
}

fn contains([lo, hi]: Bounds, [a, b]: Bounds) -> bool {
    (0..3).all(|i| lo[i] <= a[i] + EPS && hi[i] + EPS >= b[i])
}

fn intersects([lo, hi]: Bounds, [a, b]: Bounds) -> bool {
    (0..3).all(|i| hi[i] >= a[i] && lo[i] <= b[i])
}

/// ⛲️ Resolves the selected top-face point, stationary cycles and measured full-breakthrough envelope.
pub fn plan(stock: Bounds, steel: bool, datum: Point, axis: Point, n: Nozzle, w: Witness, occupied: &[Bounds]) -> Result<Plan, &'static str> {
    if !steel { return Err("Material"); }
    if ![stock, w.bed, w.catcher, w.left_support, w.right_support].into_iter().chain(occupied.iter().copied()).all(valid)
        || !datum.into_iter().all(f64::is_finite) || !w.water_level.is_finite() { return Err("Invalid"); }
    if axis != [0.0, 0.0, -1.0] { return Err("Axis"); }
    let [lo, hi] = stock;
    let [x, y, z] = datum;
    let thickness = hi[2] - lo[2];
    if (z - hi[2]).abs() > EPS { return Err("Datum"); }
    if ![n.rated_thickness, n.entry_radius, n.exit_radius, n.nozzle_diameter, n.standoff, n.max_standoff, n.approach, n.body_radius, n.body_height,
          n.bed_width, n.bed_depth, n.catch_clearance, n.min_water_depth].into_iter().all(|v| v.is_finite() && v > 0.0)
        || n.exit_radius < n.nozzle_diameter || n.exit_radius > n.entry_radius || n.standoff > n.max_standoff
        || n.body_radius <= n.entry_radius || n.catch_clearance <= n.entry_radius { return Err("Tool"); }
    if thickness > n.rated_thickness + EPS { return Err("Depth"); }
    if (0..2).any(|i| datum[i] - n.entry_radius <= lo[i] + EPS || datum[i] + n.entry_radius >= hi[i] - EPS) { return Err("Edge"); }
    if ![n.prime_pressure, n.pierce_pressure, n.max_pressure].into_iter().all(|v| v.is_finite() && v > 0.0)
        || n.prime_pressure >= n.pierce_pressure || n.pierce_pressure > n.max_pressure { return Err("Pressure"); }
    if ![n.prime_seconds, n.pierce_seconds, n.breakthrough_rate, n.max_stationary_seconds].into_iter().all(|v| v.is_finite() && v > 0.0)
        || n.pierce_seconds * n.breakthrough_rate + EPS < thickness || n.prime_seconds + n.pierce_seconds > n.max_stationary_seconds { return Err("Time"); }
    if !w.caught || !w.abrasive_ready || !w.breakthrough_observed { return Err("Setup"); }
    let tip = hi[2] + n.standoff;
    let safe = tip + n.approach;
    let slab = |r: f64, bottom: f64, top: f64| [[x - r, y - r, bottom], [x + r, y + r, top]];
    let head = slab(n.body_radius, tip, safe + n.body_height);
    let discharge = slab(n.catch_clearance, w.water_level, lo[2]);
    if w.water_level >= lo[2] || w.catcher[1][2] > lo[2] || w.water_level > w.catcher[1][2]
        || w.water_level - w.catcher[0][2] + EPS < n.min_water_depth
        || !contains(w.catcher, slab(n.catch_clearance, w.water_level, w.catcher[1][2])) { return Err("Catch"); }
    let [left, right] = [w.left_support, w.right_support];
    let row = |a: Bounds| (a[1][2] - lo[2]).abs() <= EPS
        && a[0][1] <= lo[1] + EPS && a[1][1] + EPS >= hi[1];
    let overlap = |a: Bounds| a[1][0].min(hi[0]) - a[0][0].max(lo[0]);
    if !row(left) || !row(right) || left[1][0] >= right[0][0]
        || left[1][0] >= discharge[0][0] || right[0][0] <= discharge[1][0]
        || overlap(left).min(overlap(right)) + EPS < (hi[0] - lo[0]) * 0.15 { return Err("Support"); }
    if w.bed[1][0] - w.bed[0][0] > n.bed_width + EPS || w.bed[1][1] - w.bed[0][1] > n.bed_depth + EPS
        || ![stock, head, w.catcher, left, right].into_iter().all(|b| contains(w.bed, b)) { return Err("Bed"); }
    if occupied.iter().copied().any(|b| intersects(head, b) || intersects(discharge, b)) { return Err("Obstruction"); }
    let [r, s] = [n.entry_radius, n.exit_radius];
    Ok(Plan {
        centers: [[x, y, hi[2]], [x, y, lo[2]]],
        radii: [r, s],
        nozzle_path: [[x, y, safe], [x, y, tip], [x, y, safe]],
        swept_head: head,
        discharge,
        cycles: [Cycle { pressure: n.prime_pressure, seconds: n.prime_seconds }, Cycle { pressure: n.pierce_pressure, seconds: n.pierce_seconds }],
        removed: std::f64::consts::PI * thickness * (r*r + r*s + s*s) / 3.0,
    })
}
