import assert from "node:assert/strict";
import { readFile as liveRead } from "node:fs/promises";
import { resolve } from "node:path";

const artifact="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d";
const inference=artifact+"/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences";
const cut=artifact+"/🔨️modules/🪚️cut-planning", planning=inference+"/🛠️machine-planning";
const plannedEdits=[];
function splice(value,anchor,replacement) {
    assert.equal(value.split(anchor).length,2,anchor);
    return value.replace(anchor,()=>replacement);
}
async function edit(path,patch) {
    const before=globalThis.cncPeckPrefix?.get(path)??await liveRead(path,"utf8");
    plannedEdits.push([path,before,patch(before)]);
}
function add(path,before){
    assert(!globalThis.cncPeckPrefix?.has(path));
    plannedEdits.push([path,null,before]);
}
add(cut+"/🪵️cnc-peck/🦀️.rs",await liveRead(import.meta.dir+"/cnc-router-peck-bore-planner.rs","utf8"));
await edit(cut+"/🦀️.rs",s=>splice(s,"pub mod hollow_chisel_mortiser;","pub mod hollow_chisel_mortiser;\n#[path = \"🪵️cnc-peck/🦀️.rs\"]\npub mod cnc_peck;"));
await edit(planning+"/🦀️.rs",s=>splice(s,"pub use process3d_cut_plans::hollow_chisel_mortiser;","pub use process3d_cut_plans::hollow_chisel_mortiser;\npub use process3d_cut_plans::cnc_peck;\n#[path = \"🪵️cnc-peck/🦀️.rs\"]\npub mod cnc_peck_boundary;"));
add(planning+"/🪵️cnc-peck/🦀️.rs",`//! 🪵️ Certified pointed CNC peck drilling.
use crate::cnc_peck::{Bounds,Drill,Machine,Hold,Plan,plan};
use semio_framework_3d_brep_engine::{Brep,BrepError,GeometryHandle};
use semio_s_artifact_process_process3d_records::document_records::{ProcessMeasure,StockMaterial};
/// 🔎️ Certifies material, witnessed workholding, peck route and every live obstruction.
pub fn certified_cnc_peck(stock:Option<(StockMaterial,Bounds)>,measure:&ProcessMeasure,occupied:impl IntoIterator<Item=Bounds>)->Result<Plan,&'static str>{
 let Some((material,bounds))=stock else{return Err("CNC peck needs certified timber")};
 let ProcessMeasure::CncRouterPeckBore{radius,depth,point_angle,flute_length,peck_depth,chip_clearance,bed_width,bed_depth,stroke,approach,minimum_web,minimum_edge,cup_radius,collet_radius,collet_height,collet_bottom_offset,spindle_radius,spindle_height,spindle_bottom_offset,hood_size,hood_offset,datum,bed_min,bed_max,cup_one,cup_two,cup_three,vacuum_confirmed,extraction_confirmed}=measure else{return Err("expected CNC peck bore")};
 let drill=Drill{radius:*radius,depth:*depth,point_angle:*point_angle,flute_length:*flute_length,peck_depth:*peck_depth,chip_clearance:*chip_clearance};
 let machine=Machine{bed_width:*bed_width,bed_depth:*bed_depth,stroke:*stroke,approach:*approach,minimum_web:*minimum_web,minimum_edge:*minimum_edge,cup_radius:*cup_radius,collet_radius:*collet_radius,collet_height:*collet_height,collet_bottom_offset:*collet_bottom_offset,spindle_radius:*spindle_radius,spindle_height:*spindle_height,spindle_bottom_offset:*spindle_bottom_offset,hood_size:*hood_size,hood_offset:*hood_offset};
 let hold=Hold{bed:[*bed_min,*bed_max],cups:[*cup_one,*cup_two,*cup_three],vacuum:*vacuum_confirmed,extraction:*extraction_confirmed};
 let occupied:Vec<_>=occupied.into_iter().collect();plan(bounds,material==StockMaterial::Timber,*datum,drill,machine,hold,&occupied)
}
/// 🌀️ Cuts the exact bore in a local coordinate frame and verifies its retained closed solid.
pub fn cut_cnc_peck(kernel:&mut Brep,blank:&GeometryHandle,plan:&Plan,datum:[f64;3],radius:f64)->Result<(GeometryHandle,f64),BrepError>{
 let local=kernel.translate_sync(blank,datum.map(|v|-v))?;
 let result=(||{let before=kernel.precise_volume_sync(&local)?;let cut=kernel.top_entry_bore_sync(&local,[0.0;3],radius,plan.shoulder_z-datum[2],plan.tip_z-datum[2])?;
 let result=(||{kernel.validate_gate_sync(&cut).map_err(|_|BrepError::Operation("CNC peck failed its closed-solid gate".into()))?;let after=kernel.precise_volume_sync(&cut)?;let removed=before-after;if !removed.is_finite()||(removed-plan.volume).abs()>1e-12_f64.max(plan.volume*1e-5){return Err(BrepError::Operation("CNC peck removed volume differs from pointed bore".into()));}Ok((kernel.translate_sync(&cut,datum)?,after))})();kernel.dispose_sync(&cut);result})();kernel.dispose_sync(&local);result
}
`);
await edit(inference+"/🌳tree/🦀️.rs",s=>splice(s,"    FloorSawCrosscut,","    FloorSawCrosscut,\n    CncRouterPeckBore,"));
await edit(inference+"/🦀️.rs",s=>splice(splice(s,"floor_saw,dovetail_router,curing_compound,","floor_saw,dovetail_router,curing_compound,cnc_peck,"),"floor_saw_placement_at,","cnc_peck_placement_at,floor_saw_placement_at,"));
const editInference=plannedEdits.find(([path])=>path===inference+"/🦀️.rs");
editInference[2]=splice(editInference[2],"//#endregion 🔖️CapabilityValidation",`/// 📏️ Applies workshop edge and stock rules to the certified percussion bore.
pub fn cnc_peck_rule_context(plan:&cnc_peck::Plan)->ValidationContext{
    let [minimum,maximum]=plan.stock;
    ValidationContext{
        stock_width:maximum[0]-minimum[0],
        stock_depth:maximum[1]-minimum[1],
        stock_height:maximum[2]-minimum[2],
        placement:Some(PlacementContext{edge_distance:plan.edge_clearance}),
    }
}
//#endregion 🔖️CapabilityValidation`);
await edit(inference+"/🌳tree/🧮️evaluation/🦀️.rs",s=>{
    const mount=s.split("\n").find(x=>x.startsWith("use semio_s_artifact_process_process3d_machine_planning::recipe_adapters::"));
    s=splice(s,mount,"use semio_s_artifact_process_process3d_machine_planning::cnc_peck_boundary::{certified_cnc_peck,cut_cnc_peck};\n"+mount);
    const execution="    if matches!(measure,ProcessMeasure::FloorSawCrosscut { .. }) {";
    s=splice(s,execution,`    if let ProcessMeasure::CncRouterPeckBore { radius,datum,.. }=measure {
        if !origin.is_some_and(|source|source.machine_id=="cncRouter"&&source.capability_id=="bore") {
            return Err(BrepError::InvalidInput("rotary bore requires its CNC router bore capability".into()));
        }
        let stock=input.certified_stock.map(|material|(material,[input.bounds.min,input.bounds.max]));
        let plan=certified_cnc_peck(stock,measure,std::iter::empty()).map_err(|reason|BrepError::InvalidInput(reason.into()))?;
        let (handle,volume)=cut_cnc_peck(kernel,&input.handle,&plan,*datum,*radius)?;
        let mut output=record_of(kernel,handle,input.material)?;
        output.volume=volume;
        return Ok(StepResult{outputs:vec![output],component:None,failure:None});
    }
`+execution);
    const tree="        ProcessMeasure::FloorSawCrosscut { .. } => TreeMeasureKind::FloorSawCrosscut,";
    s=splice(s,tree,tree+"\n        ProcessMeasure::CncRouterPeckBore { .. } => TreeMeasureKind::CncRouterPeckBore,");
    const validation=s.split("\n").find(x=>x.includes("let validation=validation.and_then")&&x.includes("ProcessMeasure::FloorSawCrosscut"));
    s=splice(s,validation,`            let validation=validation.and_then(|()| {
                if !matches!(step.measure,ProcessMeasure::CncRouterPeckBore { .. }) {return Ok(());}
                let stock=input_record.certified_stock.map(|m|(m,[input_record.bounds.min,input_record.bounds.max]));
                let occupied=assembly.slots.iter().enumerate().filter(|(index,slot)|*index!=input&&slot.consumer.is_none())
                    .map(|(_,slot)|[slot.record.bounds.min,slot.record.bounds.max]);
                certified_cnc_peck(stock,&step.measure,occupied).map(|_|())
            });
`+validation);
    const failed=s.split("\n").find(x=>x.includes("if state==StepState::Failed")&&x.includes("CuringCompoundSpray")&&x.includes("consumer=None"));
    s=splice(s,failed,failed.replace("ProcessMeasure::CuringCompoundSpray { .. }","ProcessMeasure::CuringCompoundSpray { .. } | ProcessMeasure::CncRouterPeckBore { .. }"));
    const preview="/// 🛞️ Binds a bounded entry pick";
    return splice(s,preview,`/// 🎯️ Snaps the selected top face and certifies the authored stopped percussion tool.
pub fn cnc_peck_placement_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,pointer:[f64;3])
    ->Result<(ProcessMeasure,crate::cnc_peck::Plan),BrepError>
{
    ProcessPreviewReplay::shared(|preview|{
        let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{
            tree.require_no_failure()?;
            let piece=tree.leaves().find(|piece|piece.id==input).ok_or_else(||BrepError::InvalidInput("rotary hammer needs a live timber".into()))?;
            let Some((StockMaterial::Timber,[minimum,maximum]))=piece.certified_stock else{return Err(BrepError::InvalidInput("rotary hammer needs certified timber".into()));};
            let tolerance=(8.0*f32::EPSILON as f64*maximum[2].abs().max(1.0)).min((maximum[2]-minimum[2])*0.001);
            if !pointer.into_iter().all(f64::is_finite)||(pointer[2]-maximum[2]).abs()>tolerance{return Err(BrepError::InvalidInput("choose the certified timber top face".into()));}
            let ProcessMeasure::CncRouterPeckBore {datum,..}=&mut measure else{return Err(BrepError::InvalidInput("expected rotary hammer".into()));};
            *datum=[pointer[0],pointer[1],maximum[2]];
            let occupied=tree.leaves().filter(|piece|piece.id!=input).map(|piece|piece.bounds);
            let plan=certified_cnc_peck(piece.certified_stock,&measure,occupied).map_err(|reason|BrepError::InvalidInput(reason.into()))?;
            Ok((measure,plan))
        });
        preview.replay.retire_unreferenced();
        result
    })
}
`+preview);
});

for (const [path,before,value] of plannedEdits) {
    assert(Buffer.byteLength(resolve(path)) <= 256, path);
    if(before===null) assert(!(await Bun.file(path).exists()),path);
    const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});
    assert.equal(fmt.exitCode,0,path+" "+fmt.stderr.toString());
}
export { plannedEdits };
console.log("Rotary hammer exact bore and guarded replay staged across "+plannedEdits.length+" paths.");
