import {writeFileSync,mkdirSync} from "node:fs";
import {createHash} from "node:crypto";
const [parentName,parentSha,stage]=process.argv.slice(2);
const g=import.meta.dir+"/🗑️generated";
const hash=bytes=>createHash("sha256").update(bytes).digest("hex");
const parentFile=Bun.file(g+"/"+parentName+"/updates.json");
const parent=await parentFile.text();
if(hash(parent)!==parentSha)throw Error("parent manifest differs");
const [path,live,,previous]=JSON.parse(parent).find(r=>r[0].endsWith("/📤️export/🏗️ifc/🦀️.rs"));
const original=await Bun.file(g+"/"+parentName+"/objects/"+previous).text();
if(hash(original)!==previous)throw Error("parent object differs");
function only(source,needle){
 if(source.split(needle).length!==2)throw Error("anchor cardinality "+needle);
 return source.indexOf(needle);
}
const before=original.indexOf("let mut previous_new_window=None;");
const end=only(original,"\nuse super::original_structural_analysis::OriginalNewDoorAuthoring;");
if(before<0||before>end)throw Error("bay predecessor source missing");
let loop=original.slice(before,end).trim().replaceAll("previous_new_window","previous_later_window").replaceAll("bay window","later ground window");
for(const [a,b] of [
 ["for ordinal in 6usize..=8{","for (ordinal,host,first) in [(12,19,5271),(13,14,5274),(14,15,5277)]{"],
 ["ordinal,11,cx","ordinal,host,cx"],
 ["host:11","host"],
 ["ordinal==6{IfcNewWindowAuthoringPredecessor::Existing(first_window_authoring.as_ref().unwrap())}","ordinal==12{IfcNewWindowAuthoringPredecessor::Door(entry_door_authoring.as_ref().unwrap())}"],
 ["    let first=5253+3*(ordinal as u64-6);\n",""],
]){
 if(!loop.includes(a))throw Error("bay transformation missing "+a);
 loop=loop.replaceAll(a,b);
}
if(loop.includes("ordinal,11")||loop.includes("5253"))throw Error("unconverted bay inputs");
const stale=only(original,"IfcNewWindowAuthoringPredecessor::Door(entry_door_authoring.as_ref().unwrap())");
const start=original.lastIndexOf("let mut cellar_window_phase=",stale);
const retired="retire_sweep_states!(entry_door_authoring,entry_door_thermal,entry_door_phase);";
const stop=only(original,retired);
if(start<0||start>stale||stale>stop||!original.slice(stale,stop).includes("Some(5267)"))throw Error("reverse custody proof missing");
const next=original.slice(0,start)+loop+"\nretire_sweep_states!(previous_later_window);\n"+original.slice(stop);
if(next.split("let mut cellar_window_phase=").length!==2)throw Error("duplicate left");
const digest=hash(next);
const directory=g+"/"+stage;
mkdirSync(directory+"/objects",{recursive:true});
writeFileSync(directory+"/objects/"+digest,next,{flag:"wx"});
const manifest=JSON.stringify([[path,live,previous,digest]]);
writeFileSync(directory+"/updates.json",manifest,{flag:"wx"});
console.log(JSON.stringify({stage,manifest:hash(manifest),previous,digest}));