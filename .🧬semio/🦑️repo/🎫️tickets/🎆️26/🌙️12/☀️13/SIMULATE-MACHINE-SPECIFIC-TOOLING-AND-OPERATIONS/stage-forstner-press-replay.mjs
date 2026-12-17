import assert from "node:assert/strict";import {readFile} from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/",fixture=await Bun.file(import.meta.dir+"/forstner-press-contract.json").json(),names=Object.keys(fixture.settings).map(k=>k.replace(/[A-Z]/g,c=>"_"+c.toLowerCase())),edits=[],once=(s,a,b)=>{assert.equal(s.split(a).length,2,a);return s.replace(a,b)};
async function edit(part,fn){let path=root+part,before=globalThis.forstnerPrefix?.get(path)??await readFile(path,"utf8"),after=fn(before);assert.notEqual(before,after);edits.push([path,before,after]);}async function add(part,fixture){let path=root+part;assert(!(await Bun.file(path).exists()));edits.push([path,null,await readFile(import.meta.dir+"/"+fixture,"utf8")]);}
await add("🛠️machine-planning/🪚️forstner-bore/🦀️.rs","forstner-press-planner.rs");await add("🧪️tests/🧫️cases/forstner-press.json","forstner-press-contract.json");
await edit("🛠️machine-planning/🦀️.rs",b=>once(b,'pub mod circular;','pub mod circular;\n#[path = "🪚️forstner-bore/🦀️.rs"]\npub mod forstner_bore;'));
await edit("🌳tree/🦀️.rs",b=>once(b,'    DiamondPowerCrosscut,','    DiamondPowerCrosscut,\n    ForstnerBore,'));
await edit("🦀️.rs",b=>{let s=once(b,'pub use evaluation::{','pub use evaluation::{forstner_bore_plan_at,');s=once(s,'pub fn diamond_power_rule_context(',`/// 🪚️ Evaluates edge and stock rules against the certified selected member.
pub fn forstner_bore_rule_context(plan:&forstner_bore::Plan)->ValidationContext {
 let min=plan.stock.min;let max=plan.stock.max;let extent=std::array::from_fn(|i|max[i]-min[i]);let local=std::array::from_fn(|i|plan.entry[i]-(min[i]+max[i])*0.5);selected_stock_rule_context([min,max]).with_placement(PlacementContext::at(extent,local))
}

pub fn diamond_power_rule_context(`);return once(s,'pub use semio_s_artifact_process_process3d_machine_planning::{','pub use semio_s_artifact_process_process3d_machine_planning::{forstner_bore,')});
await edit("🌳tree/🧮️evaluation/🦀️.rs",b=>{let helper=`fn certified_forstner_bore(stock:Option<(StockMaterial,[[f64;3];2])>,measure:&ProcessMeasure,occupied:impl IntoIterator<Item=[[f64;3];2]>)->Result<crate::forstner_bore::Plan,&'static str>{
 let (StockMaterial::Timber,[min,max])=stock.ok_or("Forstner bore needs certified timber")? else{return Err("Forstner bore needs certified timber")};
 let ProcessMeasure::ForstnerBore { ${names.join(', ')}, entry }=measure else{return Err("expected Forstner bore")};
 let profile=crate::forstner_bore::Profile { ${names.map(n=>n+': *'+n).join(', ')} };let obstacles:Vec<_>=occupied.into_iter().map(|[min,max]|crate::forstner_bore::Bounds{min,max}).collect();
 crate::forstner_bore::plan(crate::forstner_bore::Bounds{min,max},*entry,true,profile,&obstacles).map_err(|_|"Forstner spindle, web or clearance failed")
}

/// 🪚️ Plans against the selected certified timber and current live obstacles.
pub fn forstner_bore_plan_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,measure:&ProcessMeasure)->Result<crate::forstner_bore::Plan,BrepError>{
 ProcessPreviewReplay::shared(|preview| {let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{tree.require_no_failure()?;let piece=tree.leaves().find(|p|p.id==input).ok_or_else(||BrepError::InvalidInput("Forstner bore needs a live timber member".into()))?;let occupied=tree.leaves().filter(|p|p.id!=input).map(|p|p.bounds);certified_forstner_bore(piece.certified_stock,measure,occupied).map_err(|e|BrepError::InvalidInput(e.into()))});preview.replay.retire_unreferenced();result})
}

`;let s=once(b,'pub fn diamond_power_placement_at(',helper+'pub fn diamond_power_placement_at(');let line=s.split('\n').find(l=>l.trimStart().startsWith('ProcessMeasure::DiamondPowerCrosscut { .. } => TreeMeasureKind::DiamondPowerCrosscut'));assert(line);s=once(s,line,line+'\n        ProcessMeasure::ForstnerBore { .. } => TreeMeasureKind::ForstnerBore,');let validate=`            let validation=validation.and_then(|()| {if !matches!(step.measure,ProcessMeasure::ForstnerBore { .. }) {return Ok(());}let stock=input_record.certified_stock.map(|m|(m,[input_record.bounds.min,input_record.bounds.max]));let occupied=assembly.slots.iter().filter(|slot|slot.consumer.is_none()).map(|slot|[slot.record.bounds.min,slot.record.bounds.max]);certified_forstner_bore(stock,&step.measure,occupied).map(|_|())});
`;s=once(s,'            let result = if let Err(reason) = validation {',validate+'            let result = if let Err(reason) = validation {');return s});
for(const [p,,a] of edits){if(!p.endsWith('.rs'))continue;let r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(a),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,p+" "+r.stderr.toString())}export const plannedEdits=edits;console.log("Forstner admission, rule context and replay validation staged; exact cut publication pending");
