use semio_s_artifact_process_process3d_inferences::pocket_jig::{AxialSegment, Bounds, PocketJigPlan};

#[derive(Clone, Copy, Debug)]
pub struct JigLine {
    pub from: [f64; 3],
    pub to: [f64; 3],
    pub role: &'static str,
}

fn ring_point(axis: [f64; 3], center: [f64; 3], radius: f64, vertex: usize) -> [f64; 3] {
    let (sin, cos) = (std::f64::consts::TAU * vertex as f64 / 24.0).sin_cos();
    [center[0] + radius * cos, center[1] - radius * sin * axis[2], center[2] + radius * sin * axis[1]]
}

fn cylinder(out: &mut Vec<JigLine>, role: &'static str, axis: [f64; 3], segment: AxialSegment) {
    for center in [segment.from, segment.to] {
        out.extend((0..24).map(|i| JigLine {
            from: ring_point(axis, center, segment.radius, i),
            to: ring_point(axis, center, segment.radius, i + 1),
            role,
        }));
    }
    out.extend((0..24).step_by(6).map(|i| JigLine {
        from: ring_point(axis, segment.from, segment.radius, i),
        to: ring_point(axis, segment.to, segment.radius, i),
        role,
    }));
}

fn pads(out: &mut Vec<JigLine>, [lo, hi]: Bounds) {
    let points: [[f64; 3]; 8] = std::array::from_fn(|bits| {
        std::array::from_fn(|axis| if bits & (1 << axis) == 0 { lo[axis] } else { hi[axis] })
    });
    for (index, &from) in points.iter().enumerate() {
        for axis in (0..3).filter(|axis| index & (1 << axis) == 0) {
            out.push(JigLine { from, to: points[index | (1 << axis)], role: "pressure-pad" });
        }
    }
}

/// 🧰 Draws the guide sleeve, stopped bit, collar travel and supported pads.
pub fn pocket_jig_ghost_lines(plan: &PocketJigPlan) -> Vec<JigLine> {
    let axis = plan.axis;
    let mut result = Vec::new();
    for (role, segment) in [
        ("counterbore", plan.main),
        ("pilot", plan.pilot),
        ("guide-sleeve", plan.guide),
        ("guide-opening", AxialSegment { radius: plan.guide_inside, ..plan.guide }),
        ("collar-stop", plan.collar),
        ("parked-collar", plan.parked_collar),
    ] {
        cylinder(&mut result, role, axis, segment);
    }
    for i in (0..24).step_by(6) {
        result.push(JigLine {
            from: ring_point(axis, plan.parked_collar.to, plan.parked_collar.radius, i),
            to: ring_point(axis, plan.collar.to, plan.collar.radius, i),
            role: "collar-travel",
        });
    }
    for pad in plan.pads {
        pads(&mut result, pad);
    }
    result
}
