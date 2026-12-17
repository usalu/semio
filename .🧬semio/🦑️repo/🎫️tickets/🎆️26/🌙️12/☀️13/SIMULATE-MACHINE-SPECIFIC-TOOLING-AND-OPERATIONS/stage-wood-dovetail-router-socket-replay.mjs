import assert from "node:assert/strict";
import {resolve} from "node:path";
const artifact="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d";
const inf=artifact+"/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences";
const cut=artifact+"/🔨️modules/🪚️cut-planning", mp=inf+"/🛠️machine-planning";
const prefix=globalThis.dovetailRouterPrefix, plannedEdits=[];
const read=async p=>prefix?.get(p)??await Bun.file(p).text();
function once(s,a,b){assert(a&&s.split(a).length===2,a);return s.replace(a,()=>b);}
async function edit(path,rewrite){const before=await read(path);plannedEdits.push([path,before,rewrite(before)]);}
async function add(path,value){assert(!prefix?.has(path)&&!await Bun.file(path).exists(),path);plannedEdits.push([path,null,value]);}
const planner=await Bun.file(new URL("./wood-dovetail-router-socket-planner.rs",import.meta.url)).text();
await add(cut+"/🪚️dovetail/🦀️.rs",planner);
await edit(cut+"/🦀️.rs",s=>once(s,"pub mod hollow_chisel_mortiser;","pub mod hollow_chisel_mortiser;\n#[path = \"🪚️dovetail/🦀️.rs\"]\npub mod dovetail_router;"));
await edit(mp+"/🦀️.rs",s=>once(s,"pub use process3d_cut_plans::hollow_chisel_mortiser;","pub use process3d_cut_plans::hollow_chisel_mortiser;\npub use process3d_cut_plans::dovetail_router;\n#[path = \"🪚️dovetail/🦀️.rs\"]\npub mod dovetail_router_boundary;"));
const adapter=[
"//! 🪚️ Certifies and publishes the selected closed half-blind Dovetail Router socket.",
"use crate::dovetail_router::{Bounds, Fixture, Plan, Tool, plan};",
"use semio_framework_3d_brep_engine::{Brep, BrepError, GeometryHandle};",
"use semio_s_artifact_process_process3d_records::document_records::{ProcessMeasure, StockMaterial};",
"",
"/// 🛠️ Checks one witnessed, exterior-retraced route on the selected certified timber.",
"pub fn certified_dovetail(stock: Option<(StockMaterial,Bounds)>, measure: &ProcessMeasure, occupied: impl IntoIterator<Item=Bounds>) -> Result<Plan,&'static str> {",
"    let Some((material,bounds))=stock else{return Err(\"dovetail needs certified timber\");};",
"    let ProcessMeasure::DovetailRouterSocket { tail_width,joint_length,tail_depth,jig_width,grain_angle,top_radius,bottom_radius,angle,cutter_length,shank_radius,bushing_radius,channel_half_width,channel_start,channel_end,max_travel,minimum_web,minimum_edge,approach,retract,entry_clearance,body_size,datum,route_length,entry_offset,lift_offset,body_bottom,bed_min,bed_max,fence_min,fence_max,clamp_min,clamp_max,rail_a_min,rail_a_max,rail_b_min,rail_b_max,clamped,jig_registered,exit_retraced }=measure else{return Err(\"expected a dovetail socket\");};",
"    if !tail_width.is_finite()||!joint_length.is_finite()||(*tail_width-2.0*bottom_radius).abs()>1e-9||*route_length>*joint_length{return Err(\"dovetail socket must fit the authored joint width and row length\");}",
"    let tool=Tool{top_radius:*top_radius,bottom_radius:*bottom_radius,depth:*tail_depth,angle:*angle,cutter_length:*cutter_length,shank_radius:*shank_radius,bushing_radius:*bushing_radius,channel_half_width:*channel_half_width,channel_start:*channel_start,channel_end:*channel_end,max_travel:*max_travel,minimum_web:*minimum_web,minimum_edge:*minimum_edge,approach:*approach,retract:*retract,entry_clearance:*entry_clearance,body_size:*body_size,body_bottom:*body_bottom};",
"    let fixture=Fixture{bed:[*bed_min,*bed_max],fence:[*fence_min,*fence_max],clamp:[*clamp_min,*clamp_max],rail_a:[*rail_a_min,*rail_a_max],rail_b:[*rail_b_min,*rail_b_max],clamped:*clamped,jig_registered:*jig_registered,exit_retraced:*exit_retraced};",
"    plan(bounds,material==StockMaterial::Timber,*datum,*route_length,*entry_offset,*lift_offset,*grain_angle,*jig_width,tool,fixture,&occupied.into_iter().collect::<Vec<_>>())",
"}",
"",
"/// 🧱️ Preserves the timber web and publishes the measured, closed stock remainder.",
"pub fn cut_dovetail(kernel:&mut Brep, blank:&GeometryHandle, measure:&ProcessMeasure, plan:&Plan)->Result<(GeometryHandle,f64),BrepError> {",
"    let ProcessMeasure::DovetailRouterSocket{datum,route_length,tail_depth,top_radius,bottom_radius,entry_offset,..}=measure else{return Err(BrepError::InvalidInput(\"expected a dovetail socket\".into()));};",
"    let (result,volume)=kernel.dovetail_socket_sync(blank,*datum,*route_length,*tail_depth,*top_radius,*bottom_radius,-entry_offset)?;",
"    if (volume-plan.remaining).abs()>1e-12_f64.max(plan.removed*1e-5){kernel.dispose_sync(&result);return Err(BrepError::Operation(\"dovetail remainder differs from the certified asymmetric socket\".into()));}",
"    Ok((result,volume))",
"}",
""].join("\n");
await add(mp+"/🪚️dovetail/🦀️.rs",adapter);
await edit(inf+"/🌳tree/🦀️.rs",s=>once(s,"    FloorSawCrosscut,","    FloorSawCrosscut,\n    DovetailRouterSocket,"));
await edit(inf+"/🦀️.rs",s=>{
    s=once(s,"floor_saw_placement_at,","dovetail_placement_at,floor_saw_placement_at,");
    return once(s,"floor_saw,curing_compound,","floor_saw,dovetail_router,curing_compound,");
});
await edit(inf+"/🌳tree/🧮️evaluation/🦀️.rs",s=>{
    const mount=s.split("\n").find(x=>x.startsWith("use semio_s_artifact_process_process3d_machine_planning::recipe_adapters::"));
    s=once(s,mount,"use semio_s_artifact_process_process3d_machine_planning::dovetail_router_boundary::{certified_dovetail,cut_dovetail};\n"+mount);
    const execution="    if matches!(measure,ProcessMeasure::FloorSawCrosscut { .. }) {";
    const run=[
    "    if matches!(measure,ProcessMeasure::DovetailRouterSocket { .. }) {",
    "        if !origin.is_some_and(|source|source.machine_id==\"dovetailRouter\"&&source.capability_id==\"dovetail\") {return Err(BrepError::InvalidInput(\"tapered socket requires its dovetail router capability\".into()));}",
    "        let stock=input.certified_stock.map(|material|(material,[input.bounds.min,input.bounds.max]));",
    "        let plan=certified_dovetail(stock,measure,std::iter::empty()).map_err(|why|BrepError::InvalidInput(why.into()))?;",
    "        let (handle,volume)=cut_dovetail(kernel,&input.handle,measure,&plan)?;",
    "        let mut output=record_of(kernel,handle,input.material)?;",
    "        output.volume=volume;",
    "        return Ok(StepResult{outputs:vec![output],component:None,failure:None});",
    "    }",""].join("\n");
    s=once(s,execution,run+execution);
    const tree="        ProcessMeasure::FloorSawCrosscut { .. } => TreeMeasureKind::FloorSawCrosscut,";
    s=once(s,tree,tree+"\n        ProcessMeasure::DovetailRouterSocket { .. } => TreeMeasureKind::DovetailRouterSocket,");
    const validation=s.split("\n").find(x=>x.includes("let validation=validation.and_then")&&x.includes("ProcessMeasure::FloorSawCrosscut"));
    const proof=[
    "            let validation=validation.and_then(|()| {",
    "                if !matches!(step.measure,ProcessMeasure::DovetailRouterSocket { .. }) {return Ok(());}",
    "                let stock=input_record.certified_stock.map(|material|(material,[input_record.bounds.min,input_record.bounds.max]));",
    "                let occupied=assembly.slots.iter().enumerate().filter(|(index,slot)|*index!=input&&slot.consumer.is_none()).map(|(_,slot)|[slot.record.bounds.min,slot.record.bounds.max]);",
    "                certified_dovetail(stock,&step.measure,occupied).map(|_|())",
    "            });",""].join("\n");
    s=once(s,validation,proof+validation);
    const fail=s.split("\n").find(x=>x.includes("state==StepState::Failed")&&x.includes("CuringCompoundSpray")&&x.includes("consumer=None"));
    s=once(s,fail,fail.replace("ProcessMeasure::CuringCompoundSpray { .. }","ProcessMeasure::CuringCompoundSpray { .. } | ProcessMeasure::DovetailRouterSocket { .. }"));
    const place=[
    "/// 🎯️ Uses a selected top-face pick for lateral position and snaps entry to the certified open edge.",
    "pub fn dovetail_placement_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,pointer:[f64;3])->Result<(ProcessMeasure,crate::dovetail_router::Plan),BrepError> {",
    "    ProcessPreviewReplay::shared(|preview| {",
    "        let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree| {",
    "            tree.require_no_failure()?;",
    "            let piece=tree.leaves().find(|piece|piece.id==input).ok_or_else(||BrepError::InvalidInput(\"dovetail needs the selected live timber\".into()))?;",
    "            let Some((StockMaterial::Timber,[min,max]))=piece.certified_stock else{return Err(BrepError::InvalidInput(\"dovetail needs certified aligned timber\".into()));};",
    "            let tolerance=(8.0*f32::EPSILON as f64*max[2].abs().max(1.0)).min((max[2]-min[2])*0.001);",
    "            if !pointer.into_iter().all(f64::is_finite)||(pointer[2]-max[2]).abs()>tolerance||pointer[0]<min[0]-tolerance||pointer[0]>max[0]+tolerance{return Err(BrepError::InvalidInput(\"choose the certified timber top face\".into()));}",
    "            let ProcessMeasure::DovetailRouterSocket{datum,..}=&mut measure else{return Err(BrepError::InvalidInput(\"expected a dovetail socket\".into()));};",
    "            *datum=[min[0],pointer[1],max[2]];",
    "            let occupied=tree.leaves().filter(|candidate|candidate.id!=input).map(|candidate|candidate.bounds);",
    "            let plan=certified_dovetail(piece.certified_stock,&measure,occupied).map_err(|why|BrepError::InvalidInput(why.into()))?;",
    "            Ok((measure,plan))",
    "        });",
    "        preview.replay.retire_unreferenced();",
    "        result",
    "    })",
    "}",""].join("\n");
    const anchor="/// 🛞️ Binds a bounded entry pick";
    return once(s,anchor,place+anchor);
});
const rustfmt=process.env.SEMIO_DOVETAIL_RUSTFMT??Bun.which("rustfmt");
assert(rustfmt);
for(const [path,,value] of plannedEdits){
    assert(Buffer.byteLength(resolve(path))<=256,path);
    const result=Bun.spawnSync([rustfmt,"--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});
    assert.equal(result.exitCode,0,path+" "+result.stderr.toString());
}
export {plannedEdits};
console.log("Dovetail exact-machine replay staged across "+plannedEdits.length+" guarded paths. Native execution is pending.");
