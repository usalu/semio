use semio_s_artifact_process_process3d_inferences::palletizer::{Bounds,PalletizerPlan};

#[derive(Clone, Copy, Debug)]
pub struct PalletizerLine {
    pub from: [f64; 3],
    pub to: [f64; 3],
    pub role: &'static str,
}

fn box_edges(lines: &mut Vec<PalletizerLine>, [lo, hi]: Bounds, role: &'static str) {
    let point = |corner: usize| std::array::from_fn(|axis| if corner & (1 << axis) == 0 { lo[axis] } else { hi[axis] });
    for corner in 0..8 {
        for axis in (0..3).filter(|axis| corner & (1 << axis) == 0) {
            lines.push(PalletizerLine { from: point(corner), to: point(corner | (1 << axis)), role });
        }
    }
}

/// 🧤 Draws the opposing jaws, loaded trajectory and registered destination footprint.
pub fn palletizer_gesture(plan: &PalletizerPlan) -> Vec<PalletizerLine> {
    let mut result = Vec::new();
    for bounds in plan.pick_jaws { box_edges(&mut result, bounds, "closed-layer-jaw"); }
    for bounds in plan.release_jaws { box_edges(&mut result, bounds, "open-layer-jaw"); }
    for leg in plan.legs.into_iter().filter(|leg| leg.carried) {
        result.push(PalletizerLine { from: leg.from, to: leg.to, role: "loaded-layer-route" });
    }
    box_edges(&mut result, plan.destination, "registered-layer");
    result
}
