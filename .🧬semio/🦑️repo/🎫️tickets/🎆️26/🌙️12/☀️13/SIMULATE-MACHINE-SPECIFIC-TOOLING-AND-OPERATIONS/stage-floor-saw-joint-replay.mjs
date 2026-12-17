import assert from "node:assert/strict";
import { readFile as liveRead } from "node:fs/promises";
import { resolve } from "node:path";

const artifact="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d";
const inference=artifact+"/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences";
const cut=artifact+"/🔨️modules/🪚️cut-planning",planning=inference+"/🛠️machine-planning";
const prefix=globalThis.floorSawJointPrefix;
const plannedEdits=[];

function splice(value,anchor,replacement) {
    assert(anchor);
    assert.equal(value.split(anchor).length,2,anchor);
    return value.replace(anchor,()=>replacement);
}
async function edit(path,patch) {
    const before=prefix?.get(path)??await liveRead(path,"utf8");
    plannedEdits.push([path,before,patch(before)]);
}
function add(path,before) {
    assert(!prefix?.has(path));
    plannedEdits.push([path,null,before]);
}
add(cut+"/🪚️floor-joint/🦀️.rs",await liveRead(import.meta.dir+"/floor-saw-control-joint-planner.rs","utf8"));
await edit(cut+"/🦀️.rs",s=>splice(s,"pub mod hollow_chisel_mortiser;","pub mod hollow_chisel_mortiser;\n#[path = \"🪚️floor-joint/🦀️.rs\"]\npub mod floor_saw_joint;"));
await edit(planning+"/🦀️.rs",s=>splice(s,"pub use process3d_cut_plans::hollow_chisel_mortiser;","pub use process3d_cut_plans::hollow_chisel_mortiser;\npub use process3d_cut_plans::floor_saw_joint;\n#[path = \"🪚️floor-joint/🦀️.rs\"]\npub mod floor_saw_joint_boundary;"));
add(planning+"/🪚️floor-joint/🦀️.rs",`//! 🚧️ Certifies and cuts an installed floor-saw control joint.
use crate::floor_saw_joint::{plan, Bounds, FloorSaw, Plan};
use crate::plunge_groove::{stopped_disc_groove_shape, PlungeTool};
use semio_framework_3d_brep_engine::{Brep, BrepError, GeometryHandle};
use semio_s_artifact_process_process3d_records::document_records::{ProcessMeasure, StockMaterial};

/// 🦺️ Validates the concrete stock, witnessed wheel paths, and measured opening.
pub fn certified_floor_saw_joint(
    stock: Option<(StockMaterial,Bounds)>,
    measure: &ProcessMeasure,
    occupied: impl IntoIterator<Item=Bounds>,
) -> Result<Plan,&'static str>{
    let Some((material,bounds))=stock else{return Err("floor saw joint needs certified cured concrete");};
    let ProcessMeasure::FloorSawControlJoint {
        width,length,depth,minimum_web,minimum_edge,retraction,radius,kerf,max_depth,exposure,exit_clearance,
        feed_travel,minimum_side,guard_width,guard_height,axle_radius,axle_reach,wheel_radius,wheel_width,wheel_track,
        wheelbase,motor_size,motor_offset,station,feed,support_left_min,support_left_max,support_right_min,support_right_max,
    }=measure else{return Err("expected floor saw control joint");};
    let tool=FloorSaw {
        radius:*radius,kerf:*kerf,max_depth:*max_depth,exposure:*exposure,exit_clearance:*exit_clearance,
        feed_travel:*feed_travel,minimum_side:*minimum_side,guard_width:*guard_width,guard_height:*guard_height,
        axle_radius:*axle_radius,axle_reach:*axle_reach,wheel_radius:*wheel_radius,wheel_width:*wheel_width,
        wheel_track:*wheel_track,wheelbase:*wheelbase,motor_size:*motor_size,motor_offset:*motor_offset,
        support_left:[*support_left_min,*support_left_max],support_right:[*support_right_min,*support_right_max],
    };
    if !width.is_finite()||(*width-*kerf).abs()>1e-10 {
        return Err("joint width differs from the installed diamond blade");
    }
    let occupied:Vec<_>=occupied.into_iter().collect();
    let result=plan(bounds,material==StockMaterial::Concrete,[feed[0],*station,bounds[1][2]],feed[1],
        *depth,*retraction,*minimum_web,*minimum_edge,tool,&occupied)
        .map_err(|_|"floor saw depth, retained web, wheel support or swept rig is invalid")?;
    let opening=feed[1]-feed[0]+2.0*result.chord;
    if !length.is_finite()||(opening-length).abs()>1e-8_f64.max(opening.abs()*1e-10) {
        return Err("joint opening differs from the calibrated cut length");
    }
    Ok(result)
}

/// 💎️ Subtracts the exact stopped diamond-blade sweep from one closed concrete slab.
pub fn cut_floor_saw_joint(kernel:&mut Brep,blank:&GeometryHandle,plan:&Plan,tool:PlungeTool)
    ->Result<(GeometryHandle,f64),BrepError>
{
    let before=kernel.precise_volume_sync(blank)?;
    let cut=stopped_disc_groove_shape(kernel,blank,plan.centers,tool,plan.removed)?;
    match kernel.precise_volume_sync(&cut) {
        Ok(after) if (before-after-plan.removed).abs()<=1e-11_f64.max(plan.removed*1e-5)=>Ok((cut,after)),
        Ok(_)=>{kernel.dispose_sync(&cut);Err(BrepError::Operation("floor saw joint removed a different volume than its measured blade sweep".into()))}
        Err(error)=>{kernel.dispose_sync(&cut);Err(error)}
    }
}
`);
await edit(inference+"/🌳tree/🦀️.rs",s=>splice(s,"    FloorSawCrosscut,","    FloorSawCrosscut,\n    FloorSawControlJoint,"));
await edit(inference+"/🦀️.rs",s=>{
    s=splice(s,"floor_saw,curing_compound,","floor_saw,curing_compound,floor_saw_joint,");
    s=splice(s,"floor_saw_placement_at,","floor_saw_joint_placement_at,floor_saw_placement_at,");
    return splice(s,"//#endregion 🔖️CapabilityValidation",`/// 📏️ Applies workshop edge and stock rules to the certified control joint.
pub fn floor_saw_joint_rule_context(plan:&floor_saw_joint::Plan)->ValidationContext{
    let [minimum,maximum]=plan.stock;
    ValidationContext{
        stock_width:maximum[0]-minimum[0],
        stock_depth:maximum[1]-minimum[1],
        stock_height:maximum[2]-minimum[2],
        placement:Some(PlacementContext{edge_distance:plan.edge_clearance}),
    }
}
//#endregion 🔖️CapabilityValidation`);
});
await edit(inference+"/🌳tree/🧮️evaluation/🦀️.rs",s=>{
    const mount=s.split("\n").find(x=>x.startsWith("use semio_s_artifact_process_process3d_machine_planning::recipe_adapters::"));
    s=splice(s,mount,"use semio_s_artifact_process_process3d_machine_planning::floor_saw_joint_boundary::{certified_floor_saw_joint,cut_floor_saw_joint};\n"+mount);
    const execution="    if matches!(measure,ProcessMeasure::FloorSawCrosscut { .. }) {";
    s=splice(s,execution,`    if let ProcessMeasure::FloorSawControlJoint { radius,kerf,depth,minimum_web,feed_travel,.. }=measure {
        if !origin.is_some_and(|source|source.machine_id=="floorSaw"&&source.capability_id=="jointCut") {
            return Err(BrepError::InvalidInput("control joint requires its floor saw capability".into()));
        }
        let stock=input.certified_stock.map(|material|(material,[input.bounds.min,input.bounds.max]));
        let plan=certified_floor_saw_joint(stock,measure,std::iter::empty()).map_err(|reason|BrepError::InvalidInput(reason.into()))?;
        let tool=crate::plunge_groove::PlungeTool {radius:*radius,kerf:*kerf,depth:*depth,min_web:*minimum_web,travel:*feed_travel};
        let (handle,volume)=cut_floor_saw_joint(kernel,&input.handle,&plan,tool)?;
        let mut output=record_of(kernel,handle,input.material)?;
        output.volume=volume;
        return Ok(StepResult{outputs:vec![output],component:None,failure:None});
    }
`+execution);
    const tree="        ProcessMeasure::FloorSawCrosscut { .. } => TreeMeasureKind::FloorSawCrosscut,";
    s=splice(s,tree,tree+"\n        ProcessMeasure::FloorSawControlJoint { .. } => TreeMeasureKind::FloorSawControlJoint,");
    const validation=s.split("\n").find(x=>x.includes("let validation=validation.and_then")&&x.includes("ProcessMeasure::FloorSawCrosscut"));
    s=splice(s,validation,`            let validation=validation.and_then(|()| {
                if !matches!(step.measure,ProcessMeasure::FloorSawControlJoint { .. }) {return Ok(());}
                let stock=input_record.certified_stock.map(|m|(m,[input_record.bounds.min,input_record.bounds.max]));
                let occupied=assembly.slots.iter().enumerate().filter(|(index,slot)|*index!=input&&slot.consumer.is_none())
                    .map(|(_,slot)|[slot.record.bounds.min,slot.record.bounds.max]);
                certified_floor_saw_joint(stock,&step.measure,occupied).map(|_|())
            });
`+validation);
    const failed=s.split("\n").find(x=>x.includes("if state==StepState::Failed")&&x.includes("CuringCompoundSpray")&&x.includes("consumer=None"));
    s=splice(s,failed,failed.replace("ProcessMeasure::CuringCompoundSpray { .. }","ProcessMeasure::CuringCompoundSpray { .. } | ProcessMeasure::FloorSawControlJoint { .. }"));
    const preview="/// 🛞️ Binds a bounded entry pick";
    return splice(s,preview,`/// 🎯️ Centers the control joint on the selected certified slab's top surface.
pub fn floor_saw_joint_placement_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,pointer:[f64;3])
    ->Result<(ProcessMeasure,crate::floor_saw_joint::Plan),BrepError>
{
    ProcessPreviewReplay::shared(|preview|{
        let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{
            tree.require_no_failure()?;
            let piece=tree.leaves().find(|piece|piece.id==input).ok_or_else(||BrepError::InvalidInput("floor saw joint needs a live slab".into()))?;
            let Some((StockMaterial::Concrete,[minimum,maximum]))=piece.certified_stock else{return Err(BrepError::InvalidInput("floor saw joint needs certified cured concrete".into()));};
            let tolerance=(8.0*f32::EPSILON as f64*maximum[2].abs().max(1.0)).min((maximum[2]-minimum[2])*0.001);
            if !pointer.into_iter().all(f64::is_finite)||(pointer[2]-maximum[2]).abs()>tolerance{return Err(BrepError::InvalidInput("choose the certified slab top face".into()));}
            let ProcessMeasure::FloorSawControlJoint {station,feed,length,depth,radius,..}=&mut measure else{return Err(BrepError::InvalidInput("expected floor saw control joint".into()));};
            let chord=(*depth*(2.0**radius-*depth)).sqrt();
            let travel=*length-2.0*chord;
            if !travel.is_finite()||travel<=0.0{return Err(BrepError::InvalidInput("joint opening is too short for the selected cut depth".into()));}
            *station=pointer[1];
            *feed=[pointer[0]-travel*0.5,pointer[0]+travel*0.5];
            let occupied=tree.leaves().filter(|piece|piece.id!=input).map(|piece|piece.bounds);
            let plan=certified_floor_saw_joint(piece.certified_stock,&measure,occupied).map_err(|reason|BrepError::InvalidInput(reason.into()))?;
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
console.log("Floor saw installed control-joint replay staged across "+plannedEdits.length+" paths.");
