//! 🪚️ Portable circular-saw feed through a certified timber blank at a calibrated bevel.

type Bounds = [[f64; 3]; 2];

/// ⚙️ Installed upright exposure, bevel, shoe, upper guard, and motor dimensions.
#[derive(Clone, Copy, Debug)]
pub struct CircularTool {
    pub radius: f64,
    pub kerf: f64,
    pub exposure: f64,
    pub tilt: f64,
    pub travel: f64,
    pub min_side: f64,
    pub shoe_length: f64,
    pub shoe_width: f64,
    pub shoe_thickness: f64,
    pub slot_length: f64,
    pub slot_width: f64,
    pub min_shoe_bearing: f64,
    pub guard_thickness: f64,
    pub guard_start_z: f64,
    pub guard_half_width: f64,
    pub motor_size: [f64; 3],
    pub motor_offset: [f64; 3],
}

/// 🧭️ A straight positive Y feed and top-face station on the world X axis.
#[derive(Clone, Copy, Debug)]
pub struct CircularPass {
    pub station: f64,
    pub feed: [f64; 2],
}

/// 📐️ Exact XZ sections and physical tool sweeps in stock coordinates.
#[derive(Clone, Copy, Debug)]
pub struct CircularPlan {
    stock: Bounds,
    pub sections: [[[f64; 2]; 4]; 2],
    pub blade_centers: [[f64; 3]; 2],
    pub blade_axis: [f64; 3],
    pub shoe: [Bounds; 4],
    pub guard: Bounds,
    pub motor: Bounds,
    pub removed_volume: f64,
}

impl CircularPlan {
    /// 📦️ Returns the certified blank from which the two sections were cut.
    pub fn stock_bounds(&self) -> Bounds { self.stock }
}

fn positive_bounds([min, max]: Bounds, tolerance: f64) -> bool {
    min.into_iter().zip(max).all(|(low, high)| {
        low.is_finite() && high.is_finite() && (high - low).is_finite() && high - low > tolerance
    })
}

fn intersects([a, b]: Bounds, [c, d]: Bounds, tolerance: f64) -> bool {
    (0..3).all(|axis| a[axis] <= d[axis] + tolerance && b[axis] >= c[axis] - tolerance)
}

/// 📏️ Returns the certified blade chord distance needed to start and finish clear of the blank.
pub fn circular_approach(tool: CircularTool) -> f64 {
    let rim_offset = (tool.radius - tool.exposure - tool.kerf * 0.5 * tool.tilt.tan()).max(0.0);
    (tool.radius * tool.radius - rim_offset * rim_offset).sqrt()
}

/// 🚧️ Certifies full traversal at the selected bevel and conservative collision envelopes.
pub fn plan_circular_crosscut(
    stock: Bounds, certified_timber: bool, tool: CircularTool, pass: CircularPass,
    occupied: &[Bounds], tolerance: f64,
) -> Option<CircularPlan> {
    let [min, max] = stock;
    let CircularPass { station, feed: [start, end] } = pass;
    let CircularTool { radius, kerf, exposure, tilt, travel, min_side, shoe_length, shoe_width, shoe_thickness,
        slot_length, slot_width, min_shoe_bearing, guard_thickness, guard_start_z, guard_half_width, motor_size, motor_offset } = tool;
    let dimensions = [radius, kerf, exposure, travel, min_side, shoe_length, shoe_width, shoe_thickness, slot_length,
        slot_width, min_shoe_bearing, guard_thickness, guard_start_z, guard_half_width];
    if !certified_timber || !tolerance.is_finite() || tolerance <= 0.0 || !positive_bounds(stock, tolerance)
        || ![station, start, end].into_iter().chain(motor_offset).all(f64::is_finite)
        || !dimensions.into_iter().chain(motor_size).all(|value| value.is_finite() && value > tolerance)
        || !(0.0..=std::f64::consts::FRAC_PI_4).contains(&tilt) || exposure >= radius || end - start > travel {
        return None;
    }

    let (sin, cos) = tilt.sin_cos();
    let tan = sin / cos;
    let half = kerf * 0.5;
    let spindle_offset = radius - exposure;
    let center_x = station - spindle_offset * sin;
    let center_z = max[2] + spindle_offset * cos;
    let depth = max[2] - min[2];
    let far = spindle_offset + (depth + half * sin) / cos;
    let chord = |point: f64| (radius * radius - point.max(0.0).powi(2)).sqrt();
    let approach = circular_approach(tool);
    let slot_reach = chord(spindle_offset - (shoe_thickness + half * sin) / cos);
    if ![far, approach, slot_reach].into_iter().all(f64::is_finite) || far >= radius - tolerance
        || start + approach > min[1] - tolerance || end - approach < max[1] + tolerance
        || slot_length < 2.0 * slot_reach + tolerance || slot_length >= shoe_length - 2.0 * guard_thickness
        || slot_width < shoe_thickness * tan + kerf / cos + tolerance
        || slot_width + shoe_thickness * tan >= shoe_width - 2.0 * min_shoe_bearing
        || guard_start_z < shoe_thickness || guard_half_width <= half {
        return None;
    }

    let top_left = station - half / cos;
    let top_right = station + half / cos;
    let bottom_left = top_left + depth * tan;
    let bottom_right = top_right + depth * tan;
    if top_left - min[0] < min_side || max[0] - bottom_right < min_side {
        return None;
    }
    let sections = [
        [[min[0], min[2]], [bottom_left, min[2]], [top_left, max[2]], [min[0], max[2]]],
        [[bottom_right, min[2]], [max[0], min[2]], [max[0], max[2]], [top_right, max[2]]],
    ];
    let swept = |x: [f64; 2], y: [f64; 2], z: [f64; 2]| [[x[0], start + y[0], z[0]], [x[1], end + y[1], z[1]]];
    let left = station - shoe_width / 2.0;
    let right = station + shoe_width / 2.0;
    let slot = station - shoe_thickness * tan * 0.5;
    let slot_left = slot - slot_width / 2.0;
    let slot_right = slot + slot_width / 2.0;
    let length = shoe_length / 2.0;
    let slot_length = slot_length / 2.0;
    let bed = [max[2], max[2] + shoe_thickness];
    let shoe = [
        swept([left, slot_left], [-length, length], bed),
        swept([slot_right, right], [-length, length], bed),
        swept([slot_left, slot_right], [-length, -slot_length], bed),
        swept([slot_left, slot_right], [slot_length, length], bed),
    ];
    let blade_x = radius * sin + half * cos;
    let blade_z = radius * cos + half * sin;
    let blade = swept([center_x - blade_x, center_x + blade_x], [-radius, radius], [center_z - blade_z, center_z + blade_z]);
    let guard_radius = radius + guard_thickness;
    let guard_x = guard_radius * sin + guard_half_width;
    let guard = swept([center_x - guard_x, center_x + guard_x], [-guard_radius, guard_radius],
        [max[2] + guard_start_z, center_z + guard_radius * cos + guard_thickness]);
    let motor = swept(
        [center_x + motor_offset[0] - motor_size[0] / 2.0, center_x + motor_offset[0] + motor_size[0] / 2.0],
        [motor_offset[1] - motor_size[1] / 2.0, motor_offset[1] + motor_size[1] / 2.0],
        [center_z + motor_offset[2] - motor_size[2] / 2.0, center_z + motor_offset[2] + motor_size[2] / 2.0],
    );
    let tool = [blade, shoe[0], shoe[1], shoe[2], shoe[3], guard, motor];
    if motor[0][2] < bed[1] + tolerance || intersects(motor, guard, tolerance)
        || tool.into_iter().any(|bounds| !positive_bounds(bounds, tolerance))
        || occupied.iter().any(|obstacle| !positive_bounds(*obstacle, tolerance)
            || tool.into_iter().any(|bounds| intersects(bounds, *obstacle, tolerance))) {
        return None;
    }

    let removed_volume = (top_right - top_left) * (max[1] - min[1]) * depth;
    if !removed_volume.is_finite() || removed_volume <= 0.0 {
        return None;
    }
    Some(CircularPlan {
        stock, sections, blade_centers: [[center_x, start, center_z], [center_x, end, center_z]],
        blade_axis: [cos, 0.0, sin], shoe, guard, motor, removed_volume,
    })
}

