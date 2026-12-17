import assert from "node:assert/strict";
import { readFile as readDisk } from "node:fs/promises";
import { resolve } from "node:path";

const artifact = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d";
const inference = artifact + "/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences";
const cut = artifact + "/🔨️modules/🪚️cut-planning";
const planning = inference + "/🛠️machine-planning";
const read = path => globalThis.cncRouterSlotPrefix?.get(path) ?? readDisk(path, "utf8");
const plannedEdits = [];
function insert(source, anchor, next) {
    assert.equal(source.split(anchor).length, 2, anchor);
    return source.replace(anchor, () => next);
}
async function edit(path, patch) {
    const before = await read(path);
    plannedEdits.push([path,before,patch(before)]);
}
async function add(path, source) {
    assert(!(await Bun.file(path).exists()) && !globalThis.cncRouterSlotPrefix?.has(path), path);
    plannedEdits.push([path,null,source]);
}

await add(cut + "/🪵️cnc-slot/🦀️.rs", await readDisk(import.meta.dir + "/cnc-router-slot-route-planner.rs", "utf8"));
await edit(cut + "/🦀️.rs", s => insert(s,"pub mod hollow_chisel_mortiser;","pub mod hollow_chisel_mortiser;\n#[path = \"🪵️cnc-slot/🦀️.rs\"]\npub mod cnc_router_slot;"));
await edit(planning + "/🦀️.rs", s => insert(s,"pub use process3d_cut_plans::hollow_chisel_mortiser;","pub use process3d_cut_plans::hollow_chisel_mortiser;\npub use process3d_cut_plans::cnc_router_slot;\n#[path = \"🪵️cnc-slot/🦀️.rs\"]\npub mod cnc_router_boundary;"));
await add(planning + "/🪵️cnc-slot/🦀️.rs", `//! 🪵️ Workholding certification and exact blind CNC slot boundary.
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
`.replaceAll("\\n","\n"));
await edit(inference + "/🌳tree/🦀️.rs", s => insert(s,"    FloorSawCrosscut,","    FloorSawCrosscut,\n    CncRouterSlotRoute,"));
await edit(inference + "/🦀️.rs", s => insert(insert(s,"floor_saw,curing_compound,","floor_saw,curing_compound,cnc_router_slot,"),"floor_saw_placement_at,","cnc_router_slot_placement_at,floor_saw_placement_at,"));
const addRuleContext = s => insert(s,"//#endregion 🔖️CapabilityValidation",`/// 📏️ Applies workshop edge rules to the complete capsule footprint.
pub fn cnc_router_slot_rule_context(plan: &cnc_router_slot::SlotPlan) -> ValidationContext {
    let [minimum,maximum]=plan.stock;
    ValidationContext {
        stock_width: maximum[0]-minimum[0],
        stock_depth: maximum[1]-minimum[1],
        stock_height: maximum[2]-minimum[2],
        placement: Some(PlacementContext {edge_distance:plan.minimum_edge}),
    }
}
//#endregion 🔖️CapabilityValidation`);
const inferenceEdit=plannedEdits.find(([path])=>path===inference+"/🦀️.rs");
inferenceEdit[2]=addRuleContext(inferenceEdit[2]);
await edit(inference + "/🌳tree/🧮️evaluation/🦀️.rs", s => {
    const mount = "use semio_s_artifact_process_process3d_machine_planning::recipe_adapters::";
    const mountRow = s.split("\n").find(row => row.startsWith(mount));
    s=insert(s,mountRow,"use semio_s_artifact_process_process3d_machine_planning::cnc_router_boundary::{certified_cnc_slot,cut_cnc_slot};\n"+mountRow);
    const execution = "    if matches!(measure,ProcessMeasure::FloorSawCrosscut { .. }) {";
    s=insert(s,execution,`    if let ProcessMeasure::CncRouterSlotRoute { width, length, depth, approach, .. } = measure {
        if !origin.is_some_and(|source| source.machine_id == "cncRouter" && source.capability_id == "slotRoute") {
            return Err(BrepError::InvalidInput("CNC slot requires its router capability".into()));
        }
        let stock=input.certified_stock.map(|material|(material,[input.bounds.min,input.bounds.max]));
        let plan=certified_cnc_slot(stock,measure,std::iter::empty()).map_err(|reason|BrepError::InvalidInput(reason.into()))?;
        let cut=crate::cnc_router_slot::SlotCut {width:*width,length:*length,depth:*depth};
        let (handle,volume)=cut_cnc_slot(kernel,&input.handle,&plan,cut,*approach)?;
        let mut output=record_of(kernel,handle,input.material)?;
        output.volume=volume;
        return Ok(StepResult{outputs:vec![output],component:None,failure:None});
    }
`+execution);
    const tree = "        ProcessMeasure::FloorSawCrosscut { .. } => TreeMeasureKind::FloorSawCrosscut,";
    s=insert(s,tree,tree+"\n        ProcessMeasure::CncRouterSlotRoute { .. } => TreeMeasureKind::CncRouterSlotRoute,");
    const validation = "            let result = if let Err(reason) = validation {";
    s=insert(s,validation,`            let validation=validation.and_then(|()| {
                if !matches!(step.measure,ProcessMeasure::CncRouterSlotRoute { .. }) { return Ok(()); }
                let stock=input_record.certified_stock.map(|material|(material,[input_record.bounds.min,input_record.bounds.max]));
                let occupied=assembly.slots.iter().enumerate().filter(|(index,slot)|*index!=input&&slot.consumer.is_none())
                    .map(|(_,slot)|[slot.record.bounds.min,slot.record.bounds.max]);
                certified_cnc_slot(stock,&step.measure,occupied).map(|_|())
            });
`+validation);
    const leaf = s.split("\n").find(line=>line.includes("if state==StepState::Failed") && line.includes("CuringCompoundSpray") && line.includes("consumer=None"));
    s=insert(s,leaf,leaf.replace("ProcessMeasure::CuringCompoundSpray { .. }","ProcessMeasure::CuringCompoundSpray { .. } | ProcessMeasure::CncRouterSlotRoute { .. }"));
    const preview = "/// 🛞️ Binds a bounded entry pick";
    return insert(s,preview,`/// 🎯️ Snaps a top-face pick to live timber and validates the authored vacuum setup.
pub fn cnc_router_slot_placement_at(
    scene: &ProcessWorkingScene, cursor: usize, input: &str, mut measure: ProcessMeasure, pointer: [f64;3],
) -> Result<(ProcessMeasure, crate::cnc_router_slot::SlotPlan), BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece = tree.leaves().find(|piece|piece.id==input).ok_or_else(||BrepError::InvalidInput("CNC slot needs a live timber member".into()))?;
            let Some((StockMaterial::Timber,[lo,hi]))=piece.certified_stock else { return Err(BrepError::InvalidInput("CNC slot needs certified timber".into())); };
            let tolerance=(8.0*f32::EPSILON as f64*hi[2].abs().max(1.0)).min((hi[2]-lo[2])*0.001);
            if !pointer.into_iter().all(f64::is_finite)||(pointer[2]-hi[2]).abs()>tolerance {
                return Err(BrepError::InvalidInput("choose the certified timber top face".into()));
            }
            let ProcessMeasure::CncRouterSlotRoute {datum,..}=&mut measure else { return Err(BrepError::InvalidInput("expected CNC router slot".into())); };
            *datum=[pointer[0],pointer[1],hi[2]];
            let occupied=tree.leaves().filter(|piece|piece.id!=input).map(|piece|piece.bounds);
            let plan=certified_cnc_slot(piece.certified_stock,&measure,occupied).map_err(|reason|BrepError::InvalidInput(reason.into()))?;
            Ok((measure,plan))
        });
        preview.replay.retire_unreferenced();
        result
    })
}
`+preview);
});
for (const [path,,value] of plannedEdits) {
    assert(Buffer.byteLength(resolve(path)) <= 256, path);
    const formatted = Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{
        stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe",
    });
    assert.equal(formatted.exitCode,0,path+" "+formatted.stderr.toString());
}
export { plannedEdits };
console.log("CNC slot replay carrier and exact cutter staged across "+plannedEdits.length+" paths.");
