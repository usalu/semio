//! 🛞️ Plans a stopped blind joint with witnessed longitudinal wheel support.
pub type Bounds = [[f64; 3]; 2];
pub type Surface = [[f64; 2]; 2];
#[derive(Clone, Copy, Debug)]
pub struct FloorSaw {
    pub radius: f64,
    pub kerf: f64,
    pub max_depth: f64,
    pub exposure: f64,
    pub exit_clearance: f64,
    pub feed_travel: f64,
    pub minimum_side: f64,
    pub guard_width: f64,
    pub guard_height: f64,
    pub axle_radius: f64,
    pub axle_reach: f64,
    pub wheel_radius: f64,
    pub wheel_width: f64,
    pub wheel_track: f64,
    pub wheelbase: f64,
    pub motor_size: [f64; 3],
    pub motor_offset: [f64; 3],
    pub support_left: Surface,
    pub support_right: Surface,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Material,
    Invalid,
    Datum,
    Depth,
    Web,
    Travel,
    Edge,
    Support,
    Guard,
    Obstruction,
}
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    pub stock: Bounds,
    pub centers: [[f64; 3]; 2],
    pub edge_clearance: f64,
    pub blade: Bounds,
    pub guard: Bounds,
    pub axle: Bounds,
    pub motor: Bounds,
    pub wheels: [Bounds; 4],
    pub chord: f64,
    pub removed: f64,
    pub remaining: f64,
}
fn valid([a, b]: Bounds) -> bool {
    a.into_iter().zip(b).all(|(x, y)| x.is_finite() && y.is_finite() && y > x)
}
fn surface([a, b]: Surface) -> bool {
    a.into_iter().zip(b).all(|(x, y)| x.is_finite() && y.is_finite() && y > x)
}
fn hits([a, b]: Bounds, [c, d]: Bounds) -> bool {
    (0..3).all(|i| a[i] <= d[i] && b[i] >= c[i])
}
/// 🪚️ Plans a circular-ramped joint with full retraction and explicit rig envelopes.
pub fn plan(stock: Bounds, concrete: bool, datum: [f64; 3], end: f64, depth: f64, retraction: f64, web: f64, edge: f64, m: FloorSaw, occupied: &[Bounds]) -> Result<Plan, Refusal> {
    if !concrete {
        return Err(Refusal::Material);
    }
    let dims =
        [m.radius, m.kerf, m.max_depth, m.exposure, m.exit_clearance, m.feed_travel, m.minimum_side, m.guard_width, m.guard_height, m.axle_radius, m.axle_reach, m.wheel_radius, m.wheel_width, m.wheel_track, m.wheelbase, depth, retraction, web, edge];
    if !valid(stock)
        || !surface(m.support_left)
        || !surface(m.support_right)
        || !datum.into_iter().chain([end]).chain(m.motor_offset).all(f64::is_finite)
        || !dims.into_iter().chain(m.motor_size).all(|v| v.is_finite() && v > 0.0)
        || occupied.iter().any(|b| !valid(*b))
    {
        return Err(Refusal::Invalid);
    }
    let [lo, hi] = stock;
    let [x, y, z] = datum;
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    if !near(z, hi[2]) {
        return Err(Refusal::Datum);
    }
    if depth > m.max_depth || depth > m.exposure || depth >= m.radius {
        return Err(Refusal::Depth);
    }
    if z - depth - lo[2] < web {
        return Err(Refusal::Web);
    }
    if end <= x || end - x > m.feed_travel || retraction - depth < m.exit_clearance {
        return Err(Refusal::Travel);
    }
    let chord = (depth * (2.0 * m.radius - depth)).sqrt();
    let left = y - m.kerf / 2.0;
    let right = y + m.kerf / 2.0;
    let edge_clearance = (x - chord - lo[0]).min(hi[0] - end - chord).min(left - lo[1]).min(hi[1] - right);
    if edge_clearance < edge || left - lo[1] < m.minimum_side || hi[1] - right < m.minimum_side {
        return Err(Refusal::Edge);
    }
    if m.support_left[1][1] > y - m.guard_width / 2.0 || m.support_right[0][1] < y + m.guard_width / 2.0 {
        return Err(Refusal::Support);
    }
    let wheels = [[-1.0, -1.0], [-1.0, 1.0], [1.0, -1.0], [1.0, 1.0]].map(|[sy, sx]| {
        let cy = y + sy * m.wheel_track;
        let cx = sx * m.wheelbase / 2.0;
        [[x + cx - m.wheel_radius, cy - m.wheel_width / 2.0, z], [end + cx + m.wheel_radius, cy + m.wheel_width / 2.0, z + 2.0 * m.wheel_radius]]
    });
    for (i, w) in wheels.iter().enumerate() {
        let [a, b] = if i < 2 { m.support_left } else { m.support_right };
        if a[0] > w[0][0] || b[0] < w[1][0] || a[1] > w[0][1] || b[1] < w[1][1] {
            return Err(Refusal::Support);
        }
    }
    if m.guard_width < m.kerf || m.guard_height < 2.0 * m.radius - depth || m.axle_reach <= m.kerf / 2.0 {
        return Err(Refusal::Guard);
    }
    let center = z + m.radius - depth;
    let blade = [[x - m.radius, left, z - depth], [end + m.radius, right, z + 2.0 * m.radius - depth + retraction]];
    let guard = [[x - m.radius, y - m.guard_width / 2.0, z], [end + m.radius, y + m.guard_width / 2.0, z + m.guard_height + retraction]];
    let axle = [[x - m.axle_radius, y - m.axle_reach, center - m.axle_radius], [end + m.axle_radius, y + m.axle_reach, center + m.axle_radius + retraction]];
    let motor = [
        [x + m.motor_offset[0] - m.motor_size[0] / 2.0, y + m.motor_offset[1] - m.motor_size[1] / 2.0, z + m.motor_offset[2] - m.motor_size[2] / 2.0],
        [end + m.motor_offset[0] + m.motor_size[0] / 2.0, y + m.motor_offset[1] + m.motor_size[1] / 2.0, z + m.motor_offset[2] + m.motor_size[2] / 2.0],
    ];
    if motor[0][2] < z || hits(motor, guard) || hits(motor, blade) || wheels.iter().any(|w| hits(*w, motor) || hits(*w, guard) || hits(*w, blade)) {
        return Err(Refusal::Guard);
    }
    for &o in occupied {
        if hits(o, stock) || [blade, guard, axle, motor].into_iter().chain(wheels).any(|p| hits(o, p)) {
            return Err(Refusal::Obstruction);
        }
    }
    let r = m.radius;
    let c = r - depth;
    let area = (end - x) * depth + r * r * (c / r).acos() - c * chord;
    let removed = area * m.kerf;
    let remaining = (hi[0] - lo[0]) * (hi[1] - lo[1]) * (hi[2] - lo[2]) - removed;
    if !removed.is_finite() || removed <= 0.0 || !remaining.is_finite() || remaining <= 0.0 {
        return Err(Refusal::Invalid);
    }
    Ok(Plan { stock, centers: [datum, [end, y, z]].map(|[a, b, _]| [a, b, center]), edge_clearance, blade, guard, axle, motor, wheels, chord, removed, remaining })
}
