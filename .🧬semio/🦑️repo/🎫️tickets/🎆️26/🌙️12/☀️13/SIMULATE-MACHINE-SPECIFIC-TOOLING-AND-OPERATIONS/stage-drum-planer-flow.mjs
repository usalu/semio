import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {plannedEdits as miter} from "./stage-sliding-miter-flow.mjs";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/",path=root+"🧬️schema/📸️snapshot/🔀️flow-and-scene-converters/🦀️.rs";
const contract=JSON.parse(await readFile(import.meta.dir+"/drum-planer-contract.json","utf8")),fixture=JSON.parse(await readFile(import.meta.dir+"/drum-planer-pass.json","utf8"));
const snake=s=>s.replace(/[A-Z]/g,c=>"_"+c.toLowerCase()), once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,b)};
const before=miter.find(x=>x[0]===path)[2];let s=before;
const rows=contract.variants.map(v=>({...v,tool:fixture.cases.find(x=>x.id===v.fixtureId).tool}));
let a=" | ProcessMeasure::SlidingMiter { .. } => None,";assert.equal(s.split(a).length,3);s=s.replaceAll(a," | ProcessMeasure::SlidingMiter { .. }"+rows.map(v=>" | ProcessMeasure::"+v.kind+" { .. }").join("")+" => None,");
for(const v of rows){const entries=Object.entries(v.tool),fields=entries.map(([key])=>snake(key)),items=entries.flatMap(([key,value])=>Array.isArray(value)?value.map((_,i)=>({key:key+i,field:snake(key)+"["+i+"]",signed:v.signed.includes(key)})):[{key,field:snake(key),signed:v.authored.includes(key)}]);
 let i=s.indexOf("        ProcessMeasure::SlidingMiter {");assert(i>=0);s=s.slice(0,i)+"        ProcessMeasure::"+v.kind+" { "+fields.join(",")+",feed } => {for (key,value) in ["+items.map(x=>"(\""+x.key+"\","+(/\[/.test(x.field)?"&":"")+x.field+")").join(",")+",(\"feedStart\",&feed[0]),(\"feedEnd\",&feed[1])] {params.push(FlowParam{key:key.into(),value:value.to_string()});}}\n"+s.slice(i);
 i=s.indexOf('        "slidingMiter" =>');assert(i>=0);const get=(key,signed)=>"required_"+(signed?"finite":"positive")+"(\""+key+"\")?";const construct=entries.map(([key,value])=>snake(key)+":"+(Array.isArray(value)?"["+value.map((_,i)=>get(key+i,v.signed.includes(key))).join(",")+"]":get(key,v.authored.includes(key)))).join(",");
 s=s.slice(0,i)+'        "'+v.slug+'" => {if node.params.iter().any(|p|p.key.starts_with("pose")) {return Err("drum pass has no pose".into());}let start=required_finite("feedStart")?;let end=required_finite("feedEnd")?;if start>=end{return Err("invalid drum pass feed".into());}ProcessMeasure::'+v.kind+' {'+construct+',feed:[start,end]} }\n'+s.slice(i);
}
const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(s),stdout:"ignore",stderr:"pipe"});assert.equal(fmt.exitCode,0,fmt.stderr.toString());assert(!Bun.argv.includes("--apply"));export const plannedEdits=[[path,before,s]];console.log("Drum Flow staged over miter prefix.");
