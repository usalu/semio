//! 🛢️ Cutter drum, rollers, fence, and split-bed preview for the admitted feed.

use semio_s_artifact_process_process3d_inferences::planer::PlanerPlan;

/// 🖼️ A line segment identified by the physical part of the virtual machine.
#[derive(Clone, Debug)]
pub struct PlanerSegment {
    pub role: &'static str,
    pub from: [f64; 3],
    pub to: [f64; 3],
}

fn box_lines(segment: &mut impl FnMut(&'static str, [f64; 3], [f64; 3]), role: &'static str, [min, max]: [[f64; 3]; 2]) {
    let point = |index: usize| std::array::from_fn(|axis| if index & (1 << axis) == 0 { min[axis] } else { max[axis] });
    for index in 0..8 {
        for mask in [1, 2, 4] {
            if index & mask == 0 { segment(role, point(index), point(index | mask)); }
        }
    }
}

fn drum_lines(
    segment: &mut impl FnMut(&'static str, [f64; 3], [f64; 3]), role: &'static str, [min, max]: [[f64; 3]; 2],
) {
    let y = (min[1] + max[1]) * 0.5;
    let z = (min[2] + max[2]) * 0.5;
    let radius = (max[2] - min[2]) * 0.5;
    let point = |x, i| {
        let angle = std::f64::consts::TAU * i as f64 / 32.0;
        [x, y + radius * angle.cos(), z + radius * angle.sin()]
    };
    for x in [min[0], max[0]] {
        for sample in 0..32 { segment(role, point(x, sample), point(x, sample + 1)); }
    }
    for i in [0, 8, 16, 24] { segment(role, point(min[0], i), point(max[0], i)); }
}

/// 📐️ Outlines the fixture and cutter at both admitted extremes in the stock frame.
pub fn drum_planer_preview_segments(plan: &PlanerPlan, thicknesser: bool) -> Option<Vec<PlanerSegment>> {
    let fixture_roles: &[&str] = if thicknesser {
        &["outfeed-roller", "infeed-roller", "hood-side", "hood-side", "hood-top", "bed"]
    } else {
        &["fence", "bridge-guard", "outfeed-table", "infeed-table"]
    };
    let travel = plan.axis[1][1] - plan.axis[0][1];
    if !travel.is_finite() || travel <= 0.0 || fixture_roles.len() != plan.fixture.len() { return None; }
    let mut result = Vec::new();
    let mut line = |role, from, to| result.push(PlanerSegment { role, from, to });
    let tools = std::iter::once(("cutter", plan.cutter)).chain(fixture_roles.iter().copied().zip(plan.fixture.iter().copied()));
    for (role, [min, max]) in tools {
        for index in 0..2 {
            let [mut start, mut end] = [min, max];
            if index == 0 { end[1] -= travel; } else { start[1] += travel; }
            if !(0..3).all(|axis| start[axis].is_finite() && end[axis].is_finite() && end[axis] > start[axis]) { return None; }
            if matches!(role, "cutter" | "outfeed-roller" | "infeed-roller") {
                drum_lines(&mut line, role, [start, end]);
            } else {
                box_lines(&mut line, role, [start, end]);
            }
        }
    }
    line("feed", plan.axis[0], plan.axis[1]);
    Some(result)
}

