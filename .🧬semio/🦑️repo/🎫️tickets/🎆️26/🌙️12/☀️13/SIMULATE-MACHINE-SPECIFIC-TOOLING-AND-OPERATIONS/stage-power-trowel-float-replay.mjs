import assert from "node:assert/strict";
import {readFile as disk} from "node:fs/promises";
import {resolve} from "node:path";

const artifact="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d";
const inf=artifact+"/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences";
const cut=artifact+"/🔨️modules/🪚️cut-planning";
const prefix=globalThis.powerTrowelPrefix;
const plannedEdits=[];
const read=path=>prefix?.get(path)??disk(path,"utf8");
const once=(value,anchor,replacement)=>{
    assert(anchor);
    assert.equal(value.split(anchor).length,2,anchor);
    return value.replace(anchor,()=>replacement);
};
async function edit(path,rewrite){
    const before=await read(path);
    plannedEdits.push([path,before,rewrite(before)]);
}
function add(path,after){
    assert(!prefix?.has(path));
    plannedEdits.push([path,null,after]);
}
let planner=await disk(import.meta.dir+"/power-trowel-float-planner.rs","utf8");
planner=once(planner,"pub stock:Bounds,pub volume", "pub stock:Bounds,pub start:[f64;3],pub end:[f64;3],pub edge_clearance:f64,pub swath:Bounds,pub volume");
planner=once(planner,"Ok(Plan{stock,volume,","let swath=[[p[0]-outer,p[1]-outer,p[2]-m.finish_depth],[end+outer,p[1]+outer,p[2]]];let edge_clearance=(swept_guard[0][0]-lo[0]).min(hi[0]-swept_guard[1][0]).min(swept_guard[0][1]-lo[1]).min(hi[1]-swept_guard[1][1]);Ok(Plan{stock,start:p,end:[end,p[1],p[2]],edge_clearance,swath,volume,");
const fmtPlanner=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--emit","stdout"],{stdin:Buffer.from(planner),stdout:"pipe",stderr:"pipe"});
assert.equal(fmtPlanner.exitCode,0,fmtPlanner.stderr.toString());
add(cut+"/🧱️power-trowel/🦀️.rs",fmtPlanner.stdout.toString());
await edit(cut+"/🦀️.rs",s=>s.trimEnd()+'\n\n#[path = "🧱️power-trowel/🦀️.rs"]\npub mod power_trowel_float;\n');
await edit(inf+"/🛠️machine-planning/🦀️.rs",s=>s.trimEnd()+"\npub use process3d_cut_plans::power_trowel_float;\n");
await edit(inf+"/🌳tree/🦀️.rs",s=>once(s,"    FloorSawCrosscut,","    FloorSawCrosscut,\n    PowerTrowelFloat,"));
await edit(inf+"/🦀️.rs",s=>{
    s=once(s,"floor_saw,curing_compound,","floor_saw,curing_compound,power_trowel_float,");
    const anchor=s.split("\n").find(x=>x.startsWith("pub use evaluation::{")&&x.includes("floor_saw_placement_at"));
    s=once(s,anchor,anchor.replace("floor_saw_placement_at,","power_trowel_float_placement_at,TrowelCoverage,floor_saw_placement_at,"));
    return once(s,"//#endregion 🔖️CapabilityValidation",`/// 📏️ Applies workshop edge and stock rules to the complete guarded trowel pass.
pub fn power_trowel_float_rule_context(plan:&power_trowel_float::Plan)->ValidationContext{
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
const helpers=`/// 🧱️ Describes the bounded swept treatment region retained on this physical slab.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct TrowelCoverage {
    pub swath:[[f64;3];2],
    pub compacted_in_replay:bool,
    pub blade_count:u32,
}

fn certified_power_trowel(
    stock:Option<(StockMaterial,[[f64;3];2])>,
    vibration:Option<VibrationProgress>,
    measure:&ProcessMeasure,
    occupied:impl IntoIterator<Item=[[f64;3];2]>,
)->Result<(crate::power_trowel_float::Plan,TrowelCoverage),&'static str>{
    use crate::power_trowel_float::{Hold,Tool,plan};
    let Some((material,bounds))=stock else{return Err("surface float requires certified fresh concrete");};
    let ProcessMeasure::PowerTrowelFloat{
        blade_diameter,finish_depth,blade_count,hub_radius,blade_outer,blade_width,guard_radius,guard_height,
        motor_size,motor_offset,handle_size,handle_offset,maximum_travel,edge_clearance,
        datum,end,substrate_min,substrate_max,consolidated,surface_ready,
    }=measure else{return Err("expected a power-trowel float pass");};
    if !(2.0..=8.0).contains(blade_count)||blade_count.fract()!=0.0{return Err("trowel blade count must be an integer from two to eight");}
    let blade_count=*blade_count as u32;
    let tool=Tool{
        blade_diameter:*blade_diameter,finish_depth:*finish_depth,blade_count,hub_radius:*hub_radius,
        blade_outer:*blade_outer,blade_width:*blade_width,guard_radius:*guard_radius,guard_height:*guard_height,
        motor_size:*motor_size,motor_offset:*motor_offset,handle_size:*handle_size,handle_offset:*handle_offset,
        maximum_travel:*maximum_travel,edge_clearance:*edge_clearance,
    };
    let hold=Hold{consolidated:*consolidated,surface_ready:*surface_ready,substrate:[*substrate_min,*substrate_max]};
    let occupied:Vec<_>=occupied.into_iter().collect();
    let planned=plan(bounds,material==StockMaterial::FreshConcrete,*datum,*end,tool,hold,&occupied)
        .map_err(|_|"trowel surface, readiness, substrate, edge or equipment clearance is invalid")?;
    if vibration.is_some_and(|evidence|!evidence.latest_covers_box(planned.swath)){
        return Err("recorded compaction does not cover the planned finish swath");
    }
    let coverage=TrowelCoverage{swath:planned.swath,compacted_in_replay:vibration.is_some(),blade_count};
    Ok((planned,coverage))
}

`;
await edit(inf+"/🌳tree/🧮️evaluation/🦀️.rs",s=>{
    const witness="/// 🪵️ Modeled top-face coverage, carried with the corresponding physical member.";
    s=once(s,witness,helpers+witness);
    for(const [anchor,extra] of [
        ["    vibration: Option<VibrationProgress>,","    trowel_coverage: Vec<TrowelCoverage>,"],
    ]) s=once(s,anchor,anchor+"\n"+extra);
    const publicVibration="    pub vibration: Option<VibrationProgress>,";
    assert.equal(s.split(publicVibration).length,3);
    s=s.replaceAll(publicVibration,publicVibration+"\n    pub trowel_coverage: Vec<TrowelCoverage>,");
    s=once(s,"vibration: None, bore: None, blind_pilot: None, orbital_coverage","vibration: None, trowel_coverage:Vec::new(), bore: None, blind_pilot: None, orbital_coverage");
    s=once(s,"vibration: record.vibration, bore: record.bore","vibration: record.vibration, trowel_coverage:record.trowel_coverage.clone(), bore: record.bore");
    s=once(s,"vibration: None, bore: None, blind_pilot: None });","vibration: None, trowel_coverage:Vec::new(), bore: None, blind_pilot: None });");
    s=once(s,"vibration: piece.vibration, orbital_coverage","vibration: piece.vibration, trowel_coverage:piece.trowel_coverage.clone(), orbital_coverage");
    const execution="    if matches!(measure,ProcessMeasure::FloorSawCrosscut { .. }) {";
    s=once(s,execution,`    if matches!(measure,ProcessMeasure::PowerTrowelFloat { .. }) {
        if !origin.is_some_and(|source|source.machine_id=="powerTrowel"&&source.capability_id=="troweling") {
            return Err(BrepError::InvalidInput("surface float requires its power trowel capability".into()));
        }
        let stock=input.certified_stock.map(|material|(material,[input.bounds.min,input.bounds.max]));
        let (_,coverage)=certified_power_trowel(stock,input.vibration,measure,std::iter::empty()).map_err(|reason|BrepError::InvalidInput(reason.into()))?;
        if input.trowel_coverage.len()>=128 {return Err(BrepError::InvalidInput("too many modeled trowel passes".into()));}
        let mut output=input.clone();
        output.trowel_coverage.push(coverage);
        return Ok(StepResult{outputs:vec![output],component:None,failure:None});
    }
`+execution);
    const tree="        ProcessMeasure::FloorSawCrosscut { .. } => TreeMeasureKind::FloorSawCrosscut,";
    s=once(s,tree,tree+"\n        ProcessMeasure::PowerTrowelFloat { .. } => TreeMeasureKind::PowerTrowelFloat,");
    const validation=s.split("\n").find(x=>x.includes("let validation=validation.and_then")&&x.includes("ProcessMeasure::FloorSawCrosscut"));
    s=once(s,validation,`            let validation=validation.and_then(|()| {
                if !matches!(step.measure,ProcessMeasure::PowerTrowelFloat { .. }) {return Ok(());}
                let stock=input_record.certified_stock.map(|m|(m,[input_record.bounds.min,input_record.bounds.max]));
                let occupied=assembly.slots.iter().enumerate().filter(|(index,slot)|*index!=input&&slot.consumer.is_none())
                    .map(|(_,slot)|[slot.record.bounds.min,slot.record.bounds.max]);
                certified_power_trowel(stock,input_record.vibration,&step.measure,occupied).map(|_|())
            });
`+validation);
    const failed=s.split("\n").find(x=>x.includes("if state==StepState::Failed")&&x.includes("CuringCompoundSpray")&&x.includes("consumer=None"));
    s=once(s,failed,failed.replace("ProcessMeasure::CuringCompoundSpray { .. }","ProcessMeasure::CuringCompoundSpray { .. } | ProcessMeasure::PowerTrowelFloat { .. }"));
    const preview="/// 🛞️ Binds a bounded entry pick";
    return once(s,preview,`/// 🎯️ Certifies the two-pick +X surface finish on the selected fresh slab.
pub fn power_trowel_float_placement_at(
    scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,start:[f64;3],finish:[f64;3],
)->Result<(ProcessMeasure,crate::power_trowel_float::Plan),BrepError>{
    ProcessPreviewReplay::shared(|preview|{
        let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{
            tree.require_no_failure()?;
            let piece=tree.leaves().find(|piece|piece.id==input).ok_or_else(||BrepError::InvalidInput("surface float needs a live slab".into()))?;
            let Some((StockMaterial::FreshConcrete,[minimum,maximum]))=piece.certified_stock else{return Err(BrepError::InvalidInput("surface float needs certified fresh concrete".into()));};
            let tolerance=(8.0*f32::EPSILON as f64*maximum[2].abs().max(1.0)).min((maximum[2]-minimum[2])*0.001);
            if !start.into_iter().chain(finish).all(f64::is_finite)||(start[2]-maximum[2]).abs()>tolerance
                ||(finish[2]-maximum[2]).abs()>tolerance||(finish[1]-start[1]).abs()>tolerance{
                return Err(BrepError::InvalidInput("choose two aligned top-face points on the fresh slab".into()));
            }
            let ProcessMeasure::PowerTrowelFloat{datum,end,..}=&mut measure else{return Err(BrepError::InvalidInput("expected surface float measure".into()));};
            *datum=[start[0],start[1],maximum[2]];
            *end=finish[0];
            let occupied=tree.leaves().filter(|piece|piece.id!=input).map(|piece|piece.bounds);
            let (plan,_)=certified_power_trowel(piece.certified_stock,piece.vibration,&measure,occupied).map_err(|reason|BrepError::InvalidInput(reason.into()))?;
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
console.log("Power Trowel zero-removal surface replay and two-point placement staged.");
export {plannedEdits};
