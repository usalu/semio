import assert from "node:assert/strict";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/", edits=[];
const once=(s,a,b)=>{assert.equal(s.split(a).length,2,a);return s.replace(a,b)};
async function edit(part,fn){let path=root+part,before=globalThis.wallChaserPrefix?.get(path)??await Bun.file(path).text(),after=fn(before);assert.notEqual(before,after);edits.push([path,before,after]);}
async function create(part,contents){let path=root+part;assert(!await Bun.file(path).exists());edits.push([path,null,contents]);}
let planner=await Bun.file(import.meta.dir+"/wall-chaser-planner.rs").text();planner=once(planner,"pub struct ChaserPlan {","pub struct ChaserPlan {pub stock:Bounds,");planner=once(planner,"Ok(ChaserPlan {wheels,","Ok(ChaserPlan {stock,wheels,");planner+="\n#[path = \"🧱️brep/🦀️.rs\"]\npub mod brep;\n#[cfg(test)]\n#[path = \"🧪️.rs\"]\nmod tests;\n";
await create("🛠️machine-planning/🧱️wall-chaser/🦀️.rs",planner);
await create("🛠️machine-planning/🧱️wall-chaser/🧱️brep/🦀️.rs",await Bun.file(import.meta.dir+"/wall-chaser-brep.rs").text());
await create("🛠️machine-planning/🧱️wall-chaser/🧪️.rs",await Bun.file(import.meta.dir+"/wall-chaser-brep-law.rs").text());
await create("🛠️machine-planning/🧱️wall-chaser/wall-chaser-twin-disc.json",await Bun.file(import.meta.dir+"/wall-chaser-twin-disc.json").text());
await edit("🛠️machine-planning/🦀️.rs",s=>once(s,"#[path = \"🪚️recipe-adapters/🦀️.rs\"]","#[path = \"🧱️wall-chaser/🦀️.rs\"]\npub mod wall_chaser;\n#[path = \"🪚️recipe-adapters/🦀️.rs\"]"));
await edit("🛠️machine-planning/🪚️recipe-adapters/🦀️.rs",s=>s+`
/// 🧱️ Certifies the installed twin discs and their full occupied envelope.
pub fn certified_wall_chaser(stock:Option<(StockMaterial,[[f64;3];2])>,measure:&ProcessMeasure,occupied:impl IntoIterator<Item=[[f64;3];2]>)->Result<(crate::wall_chaser::ChaserPlan,crate::wall_chaser::ChaserCut,crate::wall_chaser::ChaserTool),&'static str>{
 let (StockMaterial::Concrete,bounds)=stock.ok_or("wall chaser requires certified concrete")? else{return Err("wall chaser requires concrete")};
 let ProcessMeasure::WallChaserTwinKerf{width,length,depth,radius,kerf,max_depth,feed_travel,edge_web,bottom_web,shoe_length,shoe_width,shoe_offset,guard_width,guard_height,motor_size,motor_offset,dust_size,dust_offset,datum}=measure else{return Err("expected wall chaser")};
 let cut=crate::wall_chaser::ChaserCut{width:*width,length:*length,depth:*depth};
 let tool=crate::wall_chaser::ChaserTool{radius:*radius,kerf:*kerf,max_depth:*max_depth,feed_travel:*feed_travel,edge_web:*edge_web,bottom_web:*bottom_web,shoe_length:*shoe_length,shoe_width:*shoe_width,shoe_offset:*shoe_offset,guard_width:*guard_width,guard_height:*guard_height,motor_size:*motor_size,motor_offset:*motor_offset,dust_size:*dust_size,dust_offset:*dust_offset};
 let occupied:Vec<_>=occupied.into_iter().collect();let plan=crate::wall_chaser::plan_wall_chaser(bounds,true,*datum,cut,tool,&occupied).map_err(|_|"wall chaser datum, web, support or clearance failed")?;Ok((plan,cut,tool))
}
`);
await edit("🌳tree/🦀️.rs",s=>once(s,"    BiscuitJoinerSlot,","    BiscuitJoinerSlot,\n    WallChaserTwinKerf,"));
await edit("🌳tree/🧮️evaluation/🦀️.rs",s=>{
 s=once(s,"::recipe_adapters::{","::recipe_adapters::{certified_wall_chaser,");
 const marker="    if let ProcessMeasure::BiscuitJoinerSlot {radius,thickness,..}=measure {";
 s=once(s,marker,`    if matches!(measure,ProcessMeasure::WallChaserTwinKerf { .. }) {
        let stock=input.certified_stock.map(|material|(material,[input.bounds.min,input.bounds.max]));
        let (plan,cut,tool)=certified_wall_chaser(stock,measure,std::iter::empty()).map_err(|reason|BrepError::InvalidInput(reason.into()))?;
        let (handle,volume)=semio_s_artifact_process_process3d_machine_planning::wall_chaser::brep::cut_wall_chaser(kernel,&input.handle,&plan,cut,tool)?;
        let mut output=record_of(kernel,handle,input.material)?;output.volume=volume;
        return Ok(StepResult{outputs:vec![output],component:None,failure:None});
    }
`+marker);
 s=once(s,"        ProcessMeasure::BiscuitJoinerSlot { .. } => TreeMeasureKind::BiscuitJoinerSlot,","        ProcessMeasure::WallChaserTwinKerf { .. } => TreeMeasureKind::WallChaserTwinKerf,\n        ProcessMeasure::BiscuitJoinerSlot { .. } => TreeMeasureKind::BiscuitJoinerSlot,");
 const v="            let result = if let Err(reason) = validation {";
 s=once(s,v,`            let validation=validation.and_then(|()| {
                if !matches!(step.measure,ProcessMeasure::WallChaserTwinKerf { .. }) {return Ok(());}
                let stock=input_record.certified_stock.map(|material|(material,[input_record.bounds.min,input_record.bounds.max]));
                let occupied=assembly.slots.iter().filter(|slot|slot.consumer.is_none()).map(|slot|[slot.record.bounds.min,slot.record.bounds.max]);
                certified_wall_chaser(stock,&step.measure,occupied).map(|_|())
            });
`+v);
 const a="/// 🌙️ Plans the crescent against the selected certified timber edge and live fixtures.";
 return once(s,a,`/// 🧱️ Plans the centered positive-X twin kerf on the selected certified concrete panel.
pub fn wall_chaser_plan_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,measure:&ProcessMeasure)->Result<crate::wall_chaser::ChaserPlan,BrepError>{
 ProcessPreviewReplay::shared(|preview|{let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{tree.require_no_failure()?;let piece=tree.leaves().find(|p|p.id==input).ok_or_else(||BrepError::InvalidInput("wall chaser requires a live panel".into()))?;let occupied=tree.leaves().filter(|p|p.id!=input).map(|p|p.bounds);certified_wall_chaser(piece.certified_stock,measure,occupied).map(|(plan,_,_)|plan).map_err(|e|BrepError::InvalidInput(e.into()))});preview.replay.retire_unreferenced();result})
}
/// 🧱️ Projects an actual pointer onto the bounded selected certified top face.
pub fn wall_chaser_placement_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,pointer:[f64;3])->Result<(ProcessMeasure,crate::wall_chaser::ChaserPlan),BrepError>{
 ProcessPreviewReplay::shared(|preview|{let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{tree.require_no_failure()?;let piece=tree.leaves().find(|p|p.id==input).ok_or_else(||BrepError::InvalidInput("wall chaser requires a live panel".into()))?;let (_, [min,max])=piece.certified_stock.ok_or_else(||BrepError::InvalidInput("wall chaser requires certified concrete".into()))?;let tolerance=(8.0*f32::EPSILON as f64*max[2].abs().max(1.0)).min((max[2]-min[2])*0.001);if !pointer.iter().all(|v|v.is_finite())||pointer[0]<min[0]||pointer[0]>max[0]||pointer[1]<min[1]||pointer[1]>max[1]||(pointer[2]-max[2]).abs()>tolerance{return Err(BrepError::InvalidInput("pick on the selected panel top face".into()));}let ProcessMeasure::WallChaserTwinKerf{datum,..}=&mut measure else{return Err(BrepError::InvalidInput("expected wall chaser".into()))};*datum=[pointer[0],pointer[1],max[2]];let occupied=tree.leaves().filter(|p|p.id!=input).map(|p|p.bounds);let (plan,_,_)=certified_wall_chaser(piece.certified_stock,&measure,occupied).map_err(|e|BrepError::InvalidInput(e.into()))?;Ok((measure,plan))});preview.replay.retire_unreferenced();result})
}
`+a);
});
await edit("🦀️.rs",s=>{s=once(s,"machine_planning::{","machine_planning::{wall_chaser,");s=once(s,"/// 🌘️ Evaluates authored rules against the retained timber", "/// 🧱️ Evaluates ratings against the certified concrete panel.\npub fn wall_chaser_rule_context(plan:&wall_chaser::ChaserPlan)->ValidationContext{selected_stock_rule_context(plan.stock)}\n\n/// 🌘️ Evaluates authored rules against the retained timber");return once(s,"pub use evaluation::{","pub use evaluation::{wall_chaser_placement_at,wall_chaser_plan_at,");});
for(const [path,,after] of edits){if(!path.endsWith(".rs"))continue;let r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,path+" "+r.stderr.toString())}
assert(!Bun.argv.includes("--apply"));export const plannedEdits=edits;console.log("Wall chaser inference and exact B-Rep staged across "+edits.length+" files.");
