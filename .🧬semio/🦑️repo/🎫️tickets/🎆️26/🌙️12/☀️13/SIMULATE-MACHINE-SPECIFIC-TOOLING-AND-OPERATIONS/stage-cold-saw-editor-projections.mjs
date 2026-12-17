import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { plannedEdits as catalogEdits } from "./stage-cold-saw-catalog.mjs";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const contract=Bun.TOML.parse(await readFile(import.meta.dir+"/cold-saw-contract.toml","utf8")),snake=s=>s.replace(/[A-Z]/g,c=>"_"+c.toLowerCase()),fields=[...contract.bindings.positive_lengths,...contract.bindings.signed_lengths,...contract.bindings.angles].map(snake);
const descriptor=JSON.parse(catalogEdits[1][2]),catalogue=JSON.parse(descriptor.contributions.topicContributions.find(x=>x.payload?.machinesJson).payload.machinesJson),cap=catalogue.find(x=>x.id==="coldSaw").capabilities.find(x=>x.id==="coldCut"),labels=Object.fromEntries(cap.parameters.map(p=>[snake(p.id),p.label]));
export const plannedEdits=[];
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,"anchor: "+a);return s.replace(a,b)};
async function edit(part,fn){const file=root+part,before=await readFile(file,"utf8"),after=fn(before);assert.notEqual(before,after);plannedEdits.push([file,before,after]);}
await edit("🎮️commands/🔎️inspector/🦀️.rs",t=>{const a=' | ProcessMeasure::DiamondWireCrosscut { .. }';assert.equal(t.split(a).length,4);return t.replaceAll(a,a+' | ProcessMeasure::ColdSawCrosscut { .. }')});
await edit("📌️panels/🛍️catalogue/🦀️.rs",t=>{
 const a='    let geometry_checked = spot_weld || blind_rivet || twist_drill || dado || plunge || horizontal_band || chain || wire;';
 t=once(t,a,'    let cold_saw = matches!(&capability.recipe,MeasureRecipe::ColdSawCrosscut { .. });\n    let geometry_checked = spot_weld || blind_rivet || twist_drill || dado || plunge || horizontal_band || chain || wire || cold_saw;');
 const b='    if wire { summary = format!("{} · {summary}", labels.wire_pick.as_str()); }';
 return once(t,b,b+'\n    if cold_saw { summary = format!("{} · {summary}", labels.cold_saw_pick.as_str()); }');
});
await edit("📌️panels/🗿️artifact/🦀️.rs",t=>{
 let a='            ProcessMeasure::DiamondWireCrosscut { .. } => TreeMeasureKind::DiamondWireCrosscut,';
 t=once(t,a,a+'\n            ProcessMeasure::ColdSawCrosscut { .. } => TreeMeasureKind::ColdSawCrosscut,');
 a='        TreeMeasureKind::DiamondWireCrosscut => "scissors",';
 return once(t,a,a+'\n        TreeMeasureKind::ColdSawCrosscut => "scissors",');
});
await edit("📌️panels/👁️preview/🦀️.rs",t=>{
 const a='        ProcessMeasure::DiamondWireCrosscut {wire_diameter,wire_span,station,..} =>';
 const i=t.indexOf(a);assert(i>=0);
 return t.slice(0,i)+'        ProcessMeasure::ColdSawCrosscut {blade_radius,kerf,station,..} => format!("Ø {} mm · {} mm · Y {} mm",millimetres(2.0*blade_radius),millimetres(*kerf),millimetres(*station)),\n'+t.slice(i);
});
await edit("📌️panels/🔍️inspection/🦀️.rs",t=>{
 const a='        ProcessMeasure::DiamondWireCrosscut {wire_diameter,wire_span,max_section,guide_offset,return_offset,approach_clearance,exit_clearance,guide_pitch_radius,drive_pitch_radius,guide_width,drive_width,side_clearance,rail_half_width,drive_housing,station} => {';
 const z='        ProcessMeasure::ColdSawCrosscut {'+fields.join(',')+',pivot_size,slot_x,station} => {\n'+
 fields.map(k=>'            push_field(&mut fields,"process3d-play-inspector.step.cold-'+k.replaceAll('_','-')+'",if labels.is_de(){'+JSON.stringify(labels[k].de)+'}else{'+JSON.stringify(labels[k].en)+'},*'+k+');').join('\n')+
 '\n            for (id,label,value) in [("pivot-x",if labels.is_de(){"Drehpunkt X"}else{"Pivot X"},pivot_size[0]),("pivot-y",if labels.is_de(){"Drehpunkt Y"}else{"Pivot Y"},pivot_size[1]),("pivot-z",if labels.is_de(){"Drehpunkt Z"}else{"Pivot Z"},pivot_size[2]),("slot-start",if labels.is_de(){"Nutanfang X"}else{"Slot start X"},slot_x[0]),("slot-end",if labels.is_de(){"Nutende X"}else{"Slot end X"},slot_x[1]),("station",if labels.is_de(){"Trennstelle Y"}else{"Cut station Y"},*station)] {push_field(&mut fields,format!("process3d-play-inspector.step.cold-{id}"),label,value);}\n        }\n';
 return once(t,a,z+a);
});
for(const [path,,after] of plannedEdits){const r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,path+" "+r.stderr.toString());}
console.log("Cold saw catalogue, inspector, tree and readout staged across "+plannedEdits.length+" files; no production writes.");
