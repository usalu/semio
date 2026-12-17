import assert from "node:assert/strict";import {readFile} from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/",row=JSON.parse(await readFile(import.meta.dir+"/wall-saw-panel.json","utf8")).cases[0],fields=Object.keys(row.tool).map(s=>s.replace(/[A-Z]/g,c=>"_"+c.toLowerCase())),names=fields.join(","),edits=[],once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,b)};
async function edit(part,fn){const path=root+part,before=await readFile(path,"utf8");edits.push([path,before,fn(before)]);}
async function add(part,input){const path=root+part;assert(!(await Bun.file(path).exists()),path);edits.push([path,null,await readFile(import.meta.dir+"/"+input,"utf8")]);}
await add("🛠️machine-planning/🧱️wall-saw/🦀️.rs","wall-saw-panel-planner.rs");
await edit("🛠️machine-planning/🦀️.rs",s=>once(s,"pub mod sliding_miter;","pub mod sliding_miter;\n#[path = \"🧱️wall-saw/🦀️.rs\"]\npub mod wall_saw;"));
await edit("🌳tree/🦀️.rs",s=>once(s,"    SlidingMiter,","    SlidingMiter,\n    WallSawPanel,"));
await edit("🦀️.rs",s=>once(once(s,"::{chain_bar,planer,circular,orbital,sliding_miter,","::{chain_bar,planer,circular,orbital,sliding_miter,wall_saw,"),"pub use evaluation::{","pub use evaluation::{wall_saw_panel_source_signature,wall_saw_panel_placement_at,"));
await edit("🦀️.rs",s=>once(s,"fn selected_stock_rule_context(",`/// 📏️ Applies ratings to the entire selected panel.
pub fn wall_saw_panel_rule_context(plan:&wall_saw::WallSawPlan)->ValidationContext{
 selected_stock_rule_context([plan.pieces[0][0],plan.pieces[1][1]])
}
fn selected_stock_rule_context(`));
const certify=`fn certified_wall_saw_panel(stock:Option<(StockMaterial,[[f64;3];2])>,measure:&ProcessMeasure,occupied:impl IntoIterator<Item=[[f64;3];2]>)->Result<WallSawPlan,&'static str>{
 let (StockMaterial::Concrete,bounds)=stock.ok_or("wall saw requires certified aligned concrete")? else{return Err("wall saw requires declared hardened concrete")};
 let ProcessMeasure::WallSawPanel { ${names},front,station,feed,rail,anchors,left_support_min,left_support_max,right_support_min,right_support_max }=measure else{return Err("expected a wall saw panel")};
 let tool=WallSawTool{${fields.map(x=>x+':*'+x).join(',')}};
 let pass=WallSawPass{front:*front,station:*station,feed:*feed,rail:*rail};
 let supports=[[*left_support_min,*left_support_max],[*right_support_min,*right_support_max]];
 let occupied:Vec<_>=occupied.into_iter().collect();
 plan_wall_saw_panel(bounds,true,tool,pass,anchors,&supports,&occupied,Brep::annular_drill_tolerance()).ok_or("wall saw panel sweep, rail, supports or clearance is invalid")
}

`;
const signature=`/// 🔑️ Binds a fixture to its selected live source and effective replay cursor.
pub fn wall_saw_panel_source_signature(snapshot:&semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot,cursor:Option<usize>,input:&str)->Option<(u64,usize)>{
 let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
 let producer=semio_s_artifact_process_process3d_model::snapshot::piece_producer(input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);
 let cursor=cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
 ProcessPreviewReplay::shared(|preview|{let result=replay_tree(&mut preview.replay,&scene,Some(cursor)).ok().and_then(|tree|{tree.require_no_failure().ok()?;Some((tree.leaves().find(|p|p.id==input)?.signature,cursor))});preview.replay.retire_unreferenced();result})
}

`;
const placement=`/// 🧭️ Selects a strict interior station on the front face of the selected panel.
pub fn wall_saw_panel_placement_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,pointer:[f64;3])->Result<(ProcessMeasure,WallSawPlan),BrepError>{
 ProcessPreviewReplay::shared(|preview|{
  let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{
   tree.require_no_failure()?;
   let piece=tree.leaves().find(|piece|piece.id==input).ok_or_else(||BrepError::InvalidInput("wall saw input is not a live piece".into()))?;
   let [lo,hi]=piece.bounds;let tol=(8.0*f32::EPSILON as f64*lo[1].abs().max(1.0)).min((hi[1]-lo[1])*0.001);
   if !pointer.into_iter().all(f64::is_finite)||(pointer[1]-lo[1]).abs()>tol||pointer[0]<=lo[0]||pointer[0]>=hi[0]||pointer[2]<=lo[2]||pointer[2]>=hi[2]{return Err(BrepError::InvalidInput("pick a station inside the selected front face".into()))}
   let ProcessMeasure::WallSawPanel {front,station,..}=&mut measure else{return Err(BrepError::InvalidInput("expected a wall saw panel".into()))};
   *front=lo[1];*station=pointer[0];
   let occupied=tree.leaves().filter(|other|other.id!=input).map(|other|other.bounds);
   let plan=certified_wall_saw_panel(piece.certified_stock,&measure,occupied).map_err(|why|BrepError::InvalidInput(why.into()))?;Ok((measure,plan))
  });preview.replay.retire_unreferenced();result
 })
}

`;

const num=v=>Number.isInteger(v)?v+'.0':String(v),arr=v=>'['+v.map(x=>Array.isArray(x)?arr(x):num(x)).join(',')+']';
const materialTest='\n#[cfg(test)]\nmod wall_saw_material_law {\n use super::*;\n #[test] fn declared_concrete_is_required_even_after_wet_cure(){\n let measure=ProcessMeasure::WallSawPanel {'+fields.map((k,i)=>k+':'+num(Object.values(row.tool)[i])).join(',')+',front:'+num(row.front)+',station:'+num(row.station)+',feed:'+arr(row.feed)+',rail:'+arr(row.rail)+',anchors:'+arr(row.anchors)+',left_support_min:'+arr(row.supports[0][0])+',left_support_max:'+arr(row.supports[0][1])+',right_support_min:'+arr(row.supports[1][0])+',right_support_max:'+arr(row.supports[1][1])+'};\n let bounds='+arr(row.stock)+';\n assert!(certified_wall_saw_panel(Some((StockMaterial::Concrete,bounds)),&measure,[]).is_ok());\n let fresh=StockMaterial::FreshConcrete;let state=crate::curing::advance_wet_cure(crate::curing::ConcreteCuringState::default(),604800.0,true).unwrap();assert_eq!(state.moist_seconds,604800.0);\n assert!(certified_wall_saw_panel(Some((fresh,bounds)),&measure,[]).is_err());\n }\n}\n';
await edit("🌳tree/🧮️evaluation/🦀️.rs",s=>{
 s=once(s,"use crate::sliding_miter::","use crate::wall_saw::{WallSawTool,WallSawPass,WallSawPlan,plan_wall_saw_panel};\nuse crate::sliding_miter::");
 s=once(s,"fn installed_sliding_miter(",certify+"fn installed_sliding_miter(");
 s=once(s,"    if matches!(measure,ProcessMeasure::SlidingMiter { .. }) {",`    if matches!(measure,ProcessMeasure::WallSawPanel { .. }) {
        let stock=input.certified_stock.map(|material|(material,[input.bounds.min,input.bounds.max]));
        let plan=certified_wall_saw_panel(stock,measure,std::iter::empty()).map_err(|why|BrepError::InvalidInput(why.into()))?;
        return certified_box_outputs(kernel,input,plan.pieces);
    }
    if matches!(measure,ProcessMeasure::SlidingMiter { .. }) {`);
 let a='        ProcessMeasure::SlidingMiter { .. } => TreeMeasureKind::SlidingMiter,';s=once(s,a,a+'\n        ProcessMeasure::WallSawPanel { .. } => TreeMeasureKind::WallSawPanel,');
 s=once(s,"            let result = if let Err(reason) = validation {",`            let validation=validation.and_then(|()|{
                if !matches!(step.measure,ProcessMeasure::WallSawPanel { .. }){return Ok(())}
                let stock=input_record.certified_stock.map(|material|(material,[input_record.bounds.min,input_record.bounds.max]));
                let occupied=assembly.slots.iter().filter(|slot|slot.consumer.is_none()).map(|slot|[slot.record.bounds.min,slot.record.bounds.max]);
                certified_wall_saw_panel(stock,&step.measure,occupied).map(|_|())
            });
            let result = if let Err(reason) = validation {`);
 return once(s,"/// 🧭️ Fits the aligned wire fixture",signature+placement+"/// 🧭️ Fits the aligned wire fixture")+materialTest;});
for(const [path,,after] of edits){if(!path.endsWith(".rs"))continue;let r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,path+" "+r.stderr.toString());}
assert(!Bun.argv.includes("--apply"));export const plannedEdits=edits;console.log("Wall saw selected-stock replay staged.");
