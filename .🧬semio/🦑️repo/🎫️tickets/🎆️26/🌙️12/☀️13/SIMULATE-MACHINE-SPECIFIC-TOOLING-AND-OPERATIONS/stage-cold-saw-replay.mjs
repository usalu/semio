import assert from 'node:assert/strict';import {readFile} from 'node:fs/promises';const base='✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/',contract=Bun.TOML.parse(await readFile(import.meta.dir+'/cold-saw-contract.toml','utf8')),snake=s=>s.replace(/[A-Z]/g,x=>'_'+x.toLowerCase()),fields=[...contract.bindings.positive_lengths,...contract.bindings.signed_lengths,...contract.bindings.angles].map(snake),names=fields.join(','),once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,b)},edits=[];async function edit(n,fn){let path=base+n,before=await readFile(path,'utf8');edits.push([path,before,fn(before)]);}
await edit('🛠️machine-planning/🦀️.rs',s=>{let a='#[path = "⛓️chain-bar/🦀️.rs"]\npub mod chain_bar;';return once(s,a,a+'\n#[path = "🪚️cold-saw/🦀️.rs"]\npub mod cold_saw;\n#[cfg(test)]\n#[path = "../🧪️tests/🔬️unit/🪚️cold-saw/🦀️.rs"]\nmod cold_saw_tests;')});
await edit('🦀️.rs',s=>{let a='pub use semio_s_artifact_process_process3d_machine_planning::{chain_bar,dado,diamond_wire,horizontal_band,plunge_groove};';s=once(s,a,'pub use semio_s_artifact_process_process3d_machine_planning::{chain_bar,cold_saw,dado,diamond_wire,horizontal_band,plunge_groove};');a='pub use evaluation::{chain_crosscut_placement_at,';s=once(s,a,'pub use evaluation::{cold_saw_placement_at,chain_crosscut_placement_at,');a='fn selected_stock_rule_context([min,max]:[[f64;3];2]) -> ValidationContext {';return once(s,a,'/// 📏️ Applies installed cold-saw rules to the complete certified input section.\npub fn cold_saw_rule_context(plan: &cold_saw::ColdSawPlan) -> ValidationContext {\n    selected_stock_rule_context([plan.pieces[0][0],plan.pieces[1][1]])\n}\n\n'+a)});
await edit('🌳tree/🦀️.rs',s=>once(s,'    ChainBarCrosscut,\n','    ChainBarCrosscut,\n    ColdSawCrosscut,\n'));
await edit('🌳tree/🧮️evaluation/🦀️.rs',s=>{let a='use crate::chain_bar::{ChainFamily,ChainPlan,ChainStock,ChainTool,plan_chain_crosscut};';s=once(s,a,a+'\nuse crate::cold_saw::{ColdSawCut,ColdSawPlan,ColdSawSettings,plan_cold_saw};');a='fn certified_horizontal_band(';let i=s.indexOf(a);assert(i>=0);let cert=`fn certified_cold_saw(
    stock:Option<(StockMaterial,[[f64;3];2])>,measure:&ProcessMeasure,occupied:impl IntoIterator<Item=[[f64;3];2]>,
)->Result<ColdSawPlan,&'static str>{
    let ProcessMeasure::ColdSawCrosscut {${names},pivot_size,slot_x,station}=measure else{return Err("expected a cold saw crosscut")};
    let (material,[min,max])=stock.ok_or("cold saw needs a certified aligned steel bar")?;
    let pivot_x=min[0]+(max[0]-min[0])*0.5+*pivot_offset_x;
    let settings=ColdSawSettings { blade_radius:*blade_radius,kerf:*kerf,pivot:[pivot_x,min[2]+*pivot_height],arm_length:*arm_length,spindle_radius:*spindle_radius,spindle_width:*spindle_width,guard_width:*guard_width,guard_height:*guard_height,arm_width:*arm_width,pivot_size:*pivot_size,max_width:*max_width,max_height:*max_height,min_clamp_length:*min_clamp_length,min_offcut_length:*min_offcut_length,vise_clearance:*vise_clearance,jaw_thickness:*jaw_thickness,slot_y:*station,slot_width:*slot_width,slot_x:[pivot_x+slot_x[0],pivot_x+slot_x[1]],slot_clearance:*slot_clearance };
    let cut=ColdSawCut {station:*station,clamp_to:min[1]+*jaw_length,start_angle:*start_angle,end_angle:*end_angle,miter_angle:0.0};
    let occupied:Vec<_>=occupied.into_iter().collect();
    plan_cold_saw([min,max],material==StockMaterial::MildSteel,settings,cut,&occupied,Brep::annular_drill_tolerance()).ok_or("the cold saw stroke, vise, table slot, or clearance is invalid")
}

`;s=s.slice(0,i)+cert+s.slice(i);a='    if matches!(measure, ProcessMeasure::HorizontalBandCrosscut { .. }) {';i=s.indexOf(a);assert(i>=0);s=s.slice(0,i)+'    if matches!(measure, ProcessMeasure::ColdSawCrosscut { .. }) {\n        let stock=input.certified_stock.map(|material|(material,[input.bounds.min,input.bounds.max]));\n        let plan=certified_cold_saw(stock,measure,std::iter::empty()).map_err(|reason|BrepError::InvalidInput(reason.into()))?;\n        return certified_box_outputs(kernel,input,plan.pieces);\n    }\n'+s.slice(i);a='        ProcessMeasure::ChainBarCrosscut { .. } => TreeMeasureKind::ChainBarCrosscut,';s=once(s,a,a+'\n        ProcessMeasure::ColdSawCrosscut { .. } => TreeMeasureKind::ColdSawCrosscut,');a='            let result = if let Err(reason) = validation {';s=once(s,a,'            let validation=validation.and_then(|()| {\n                if !matches!(step.measure,ProcessMeasure::ColdSawCrosscut { .. }) {return Ok(());}\n                let stock=input_record.certified_stock.map(|material|(material,[input_record.bounds.min,input_record.bounds.max]));\n                let occupied=assembly.slots.iter().filter(|slot|slot.consumer.is_none()).map(|slot|[slot.record.bounds.min,slot.record.bounds.max]);\n                certified_cold_saw(stock,&step.measure,occupied).map(|_|())\n            });\n'+a);a='/// 📏️ Fits the installed horizontal band at a square station on the live selected bar.';let placement=`/// 🪚️ Fits the installed cold saw at a square station on the selected live bar.
pub fn cold_saw_placement_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,pointer:[f64;3])->Result<(ProcessMeasure,ColdSawPlan),BrepError>{
    ProcessPreviewReplay::shared(|preview| {
        let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece=tree.leaves().find(|piece|piece.id==input).ok_or_else(||BrepError::InvalidInput("cold saw input is not a live piece".into()))?;
            let ProcessMeasure::ColdSawCrosscut {station,..}=&mut measure else{return Err(BrepError::InvalidInput("expected a cold saw crosscut".into()))};
            let [minimum,maximum]=piece.bounds;let z=maximum[2];let pick_tolerance=(8.0*f32::EPSILON as f64*z.abs().max(1.0)).min((z-minimum[2])*0.001);
            if !pointer.into_iter().all(f64::is_finite)||(pointer[2]-z).abs()>pick_tolerance||pointer[0]<minimum[0]||pointer[0]>maximum[0] {return Err(BrepError::InvalidInput("pick the crosscut station on the selected top face".into()));}
            *station=pointer[1];
            let occupied=tree.leaves().filter(|other|other.id!=input).map(|other|other.bounds);
            let plan=certified_cold_saw(piece.certified_stock,&measure,occupied).map_err(|reason|BrepError::InvalidInput(reason.into()))?;
            Ok((measure,plan))
        });
        preview.replay.retire_unreferenced();result
    })
}

`;return once(s,a,placement+a)});
const newFiles=[[base+'🛠️machine-planning/🪚️cold-saw/🦀️.rs',await readFile(import.meta.dir+'/cold-saw-planner.rs','utf8')],[base+'🧪️tests/🧫️cases/cold-saw-square-cut.json',await readFile(import.meta.dir+'/cold-saw-square-cut.json','utf8')]];for(const [path] of newFiles)assert(!(await Bun.file(path).exists()),path);assert(!Bun.argv.includes('--apply'));export const plannedEdits=edits,plannedFiles=newFiles;console.log('Cold saw certified replay, rule context and placement staged; '+newFiles.length+' new files; no production writes.');
