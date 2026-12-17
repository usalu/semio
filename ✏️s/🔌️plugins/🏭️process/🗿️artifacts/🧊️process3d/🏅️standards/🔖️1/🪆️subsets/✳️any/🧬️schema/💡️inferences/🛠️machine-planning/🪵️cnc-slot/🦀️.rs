//! 🪵️ Workholding certification and exact blind CNC slot boundary.
use p3d_slot_boundaries::kernel_shapes::ProcessKernel;
use crate::cnc_router_slot::{Bounds, RouterHold, RouterTool, SlotCut, SlotPlan, plan_cnc_slot};
use semio_framework_3d_brep_engine::{Brep, BrepError, GeometryHandle};
use semio_s_artifact_process_process3d_records::document_records::{ProcessMeasure, StockMaterial};

/// 🛠️ Resolves the authored router setup against live certified stock and occupied members.
pub fn certified_cnc_slot(stock: Option<(StockMaterial, Bounds)>, measure: &ProcessMeasure, occupied: impl IntoIterator<Item = Bounds>) -> Result<SlotPlan, &'static str> {
    let Some((material, bounds)) = stock else { return Err("CNC slot needs certified timber"); };
    let ProcessMeasure::CncRouterSlotRoute { width, length, depth, bed_width, bed_depth, flute_length, stroke, approach, feed_travel, minimum_web, minimum_edge, spindle_radius, spindle_height, spindle_bottom_offset, head_size, head_offset, cup_radius, datum, bed_min, bed_max, cup_one, cup_two, cup_three, vacuum_confirmed } = measure else { return Err("expected CNC router slot"); };
    let cut = SlotCut { width: *width, length: *length, depth: *depth };
    let tool = RouterTool { bed_width: *bed_width, bed_depth: *bed_depth, flute_length: *flute_length, stroke: *stroke, approach: *approach, feed_travel: *feed_travel, minimum_web: *minimum_web, minimum_edge: *minimum_edge, spindle_radius: *spindle_radius, spindle_height: *spindle_height, spindle_bottom_offset: *spindle_bottom_offset, head_size: *head_size, head_offset: *head_offset, cup_radius: *cup_radius };
    let hold = RouterHold { bed: [*bed_min, *bed_max], cups: [*cup_one, *cup_two, *cup_three], vacuum_confirmed: *vacuum_confirmed };
    let occupied: Vec<_> = occupied.into_iter().collect();
    plan_cnc_slot(bounds, material == StockMaterial::Timber, *datum, cut, tool, hold, &occupied)
        .map_err(|_| "CNC slot path, vacuum bed, lift or clearance is invalid")
}

/// 🌀️ Subtracts the exact capsule and verifies its flat floor and closed remainder by construction.
pub fn cut_cnc_slot(kernel: &mut Brep, blank: &GeometryHandle, plan: &SlotPlan, cut: SlotCut, approach: f64) -> Result<(GeometryHandle, f64), BrepError> {
    let start = [plan.path[0][0], plan.path[0][1], plan.floor];
    let mut temporary = Vec::new();
    let result = (|| {
        let local = kernel.translate_sync(blank, start.map(|value| -value))?;
        temporary.push(local.clone());
        let before = kernel.precise_volume_sync(&local)?;
        let cutter = kernel.capsule_prism_sync(plan.path[1][0] - start[0], cut.width * 0.5, cut.depth + approach)?;
        temporary.push(cutter.clone());
        let remainder = kernel.compound_cut_sync(&local, &[cutter])?;
        temporary.push(remainder.clone());
        kernel.validate_gate_sync(&remainder).map_err(|_| BrepError::Operation("CNC slot failed the closed-solid gate".into()))?;
        let after = kernel.precise_volume_sync(&remainder)?;
        let removed = before - after;
        if !removed.is_finite() || (removed - plan.removed_volume).abs() > 1e-12_f64.max(plan.removed_volume * 1e-5) {
            return Err(BrepError::Operation("CNC slot did not remove the certified capsule volume".into()));
        }
        Ok((kernel.translate_sync(&remainder,start)?, after))
    })();
    for handle in temporary { kernel.dispose_sync(&handle); }
    result
}
