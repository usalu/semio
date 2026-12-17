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
    const before=globalThis.rotaryHammerPrefix?.get(path)??await liveRead(path,"utf8");
    plannedEdits.push([path,before,patch(before)]);
}
function add(path,before){
    assert(!globalThis.rotaryHammerPrefix?.has(path));
    plannedEdits.push([path,null,before]);
}
add(cut+"/🧱️rotary-hammer/🦀️.rs",await liveRead(import.meta.dir+"/rotary-hammer-anchor-hole-planner.rs","utf8"));
await edit(cut+"/🦀️.rs",s=>splice(s,"pub mod hollow_chisel_mortiser;","pub mod hollow_chisel_mortiser;\n#[path = \"🧱️rotary-hammer/🦀️.rs\"]\npub mod rotary_hammer;"));
await edit(planning+"/🦀️.rs",s=>splice(s,"pub use process3d_cut_plans::hollow_chisel_mortiser;","pub use process3d_cut_plans::hollow_chisel_mortiser;\npub use process3d_cut_plans::rotary_hammer;\n#[path = \"🧱️rotary-hammer/🦀️.rs\"]\npub mod rotary_hammer_boundary;"));
add(planning+"/🧱️rotary-hammer/🦀️.rs",`//! 🧱️ Certifies and cuts an ideal depth-stopped concrete anchor bore.
use crate::rotary_hammer::{Bounds,Cut,Hold,Plan,Tool,plan};
use semio_framework_3d_brep_engine::{Brep,BrepError,GeometryHandle};
use semio_s_artifact_process_process3d_records::document_records::{ProcessMeasure,StockMaterial};

/// 🔍️ Uses certified cured stock and authored support, stop and extraction witnesses.
pub fn certified_rotary_hammer(stock: Option<(StockMaterial,Bounds)>,measure:&ProcessMeasure,occupied:impl IntoIterator<Item=Bounds>)->Result<Plan,&'static str>{
    let Some((material,bounds))=stock else{return Err("rotary hammer needs certified cured concrete");};
    let ProcessMeasure::RotaryHammerAnchorBore {radius,depth,tip_length,max_drill_depth,usable_bit_length,stop_depth,approach,minimum_web,minimum_edge,collar_radius,collar_height,guard_radius,guard_height,body_size,body_offset,datum,table_min,table_max,clamp_min,clamp_max,dust_extraction_confirmed}=measure else{return Err("expected rotary hammer anchor bore");};
    let cut=Cut{radius:*radius,depth:*depth,tip_length:*tip_length};
    let tool=Tool{max_drill_depth:*max_drill_depth,usable_bit_length:*usable_bit_length,stop_depth:*stop_depth,approach:*approach,minimum_web:*minimum_web,minimum_edge:*minimum_edge,collar_radius:*collar_radius,collar_height:*collar_height,guard_radius:*guard_radius,guard_height:*guard_height,body_size:*body_size,body_offset:*body_offset};
    let hold=Hold{table:[*table_min,*table_max],clamp:[*clamp_min,*clamp_max],dust_extraction_confirmed:*dust_extraction_confirmed};
    let occupied:Vec<_>=occupied.into_iter().collect();
    plan(bounds,material==StockMaterial::Concrete,*datum,cut,tool,hold,&occupied).map_err(|_|"rotary hammer depth stop, stock support, dust extraction or clearance is invalid")
}

/// 🌀️ Publishes a validated blind cylindrical and conical boundary with the certified removal.
pub fn cut_rotary_hammer(kernel:&mut Brep,blank:&GeometryHandle,plan:&Plan,datum:[f64;3],radius:f64,tip_length:f64)->Result<(GeometryHandle,f64),BrepError>{
    let before=kernel.precise_volume_sync(blank)?;
    let cut=kernel.top_entry_bore_sync(blank,datum,radius,plan.tip+tip_length,plan.tip)?;
    let result=(||{
        kernel.validate_gate_sync(&cut).map_err(|_|BrepError::Operation("rotary hammer result failed the closed-solid gate".into()))?;
        let after=kernel.precise_volume_sync(&cut)?;
        let removed=before-after;
        if !removed.is_finite()||(removed-plan.removed_volume).abs()>1e-12_f64.max(plan.removed_volume*1e-5){
            return Err(BrepError::Operation("rotary hammer removed a different volume than its depth stop".into()));
        }
        Ok(after)
    })();
    match result {
        Ok(after)=>Ok((cut,after)),
        Err(error)=>{kernel.dispose_sync(&cut);Err(error)}
    }
}
`);
await edit(inference+"/🌳tree/🦀️.rs",s=>splice(s,"    FloorSawCrosscut,","    FloorSawCrosscut,\n    RotaryHammerAnchorBore,"));
await edit(inference+"/🦀️.rs",s=>splice(splice(s,"floor_saw,curing_compound,","floor_saw,curing_compound,rotary_hammer,"),"floor_saw_placement_at,","rotary_hammer_placement_at,floor_saw_placement_at,"));
const editInference=plannedEdits.find(([path])=>path===inference+"/🦀️.rs");
editInference[2]=splice(editInference[2],"//#endregion 🔖️CapabilityValidation",`/// 📏️ Applies workshop edge and stock rules to the certified percussion bore.
pub fn rotary_hammer_rule_context(plan:&rotary_hammer::Plan)->ValidationContext{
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
    s=splice(s,mount,"use semio_s_artifact_process_process3d_machine_planning::rotary_hammer_boundary::{certified_rotary_hammer,cut_rotary_hammer};\n"+mount);
    const execution="    if matches!(measure,ProcessMeasure::FloorSawCrosscut { .. }) {";
    s=splice(s,execution,`    if let ProcessMeasure::RotaryHammerAnchorBore { radius,tip_length,datum,.. }=measure {
        if !origin.is_some_and(|source|source.machine_id=="rotaryHammer"&&source.capability_id=="anchorHole") {
            return Err(BrepError::InvalidInput("rotary bore requires its percussion hammer capability".into()));
        }
        let stock=input.certified_stock.map(|material|(material,[input.bounds.min,input.bounds.max]));
        let plan=certified_rotary_hammer(stock,measure,std::iter::empty()).map_err(|reason|BrepError::InvalidInput(reason.into()))?;
        let (handle,volume)=cut_rotary_hammer(kernel,&input.handle,&plan,*datum,*radius,*tip_length)?;
        let mut output=record_of(kernel,handle,input.material)?;
        output.volume=volume;
        return Ok(StepResult{outputs:vec![output],component:None,failure:None});
    }
`+execution);
    const tree="        ProcessMeasure::FloorSawCrosscut { .. } => TreeMeasureKind::FloorSawCrosscut,";
    s=splice(s,tree,tree+"\n        ProcessMeasure::RotaryHammerAnchorBore { .. } => TreeMeasureKind::RotaryHammerAnchorBore,");
    const validation=s.split("\n").find(x=>x.includes("let validation=validation.and_then")&&x.includes("ProcessMeasure::FloorSawCrosscut"));
    s=splice(s,validation,`            let validation=validation.and_then(|()| {
                if !matches!(step.measure,ProcessMeasure::RotaryHammerAnchorBore { .. }) {return Ok(());}
                let stock=input_record.certified_stock.map(|m|(m,[input_record.bounds.min,input_record.bounds.max]));
                let occupied=assembly.slots.iter().enumerate().filter(|(index,slot)|*index!=input&&slot.consumer.is_none())
                    .map(|(_,slot)|[slot.record.bounds.min,slot.record.bounds.max]);
                certified_rotary_hammer(stock,&step.measure,occupied).map(|_|())
            });
`+validation);
    const failed=s.split("\n").find(x=>x.includes("if state==StepState::Failed")&&x.includes("CuringCompoundSpray")&&x.includes("consumer=None"));
    s=splice(s,failed,failed.replace("ProcessMeasure::CuringCompoundSpray { .. }","ProcessMeasure::CuringCompoundSpray { .. } | ProcessMeasure::RotaryHammerAnchorBore { .. }"));
    const preview="/// 🛞️ Binds a bounded entry pick";
    return splice(s,preview,`/// 🎯️ Snaps the selected top face and certifies the authored stopped percussion tool.
pub fn rotary_hammer_placement_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,pointer:[f64;3])
    ->Result<(ProcessMeasure,crate::rotary_hammer::Plan),BrepError>
{
    ProcessPreviewReplay::shared(|preview|{
        let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{
            tree.require_no_failure()?;
            let piece=tree.leaves().find(|piece|piece.id==input).ok_or_else(||BrepError::InvalidInput("rotary hammer needs a live slab".into()))?;
            let Some((StockMaterial::Concrete,[minimum,maximum]))=piece.certified_stock else{return Err(BrepError::InvalidInput("rotary hammer needs certified cured concrete".into()));};
            let tolerance=(8.0*f32::EPSILON as f64*maximum[2].abs().max(1.0)).min((maximum[2]-minimum[2])*0.001);
            if !pointer.into_iter().all(f64::is_finite)||(pointer[2]-maximum[2]).abs()>tolerance{return Err(BrepError::InvalidInput("choose the certified slab top face".into()));}
            let ProcessMeasure::RotaryHammerAnchorBore {datum,..}=&mut measure else{return Err(BrepError::InvalidInput("expected rotary hammer".into()));};
            *datum=[pointer[0],pointer[1],maximum[2]];
            let occupied=tree.leaves().filter(|piece|piece.id!=input).map(|piece|piece.bounds);
            let plan=certified_rotary_hammer(piece.certified_stock,&measure,occupied).map_err(|reason|BrepError::InvalidInput(reason.into()))?;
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
