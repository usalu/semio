import {writeFileSync,mkdirSync} from "node:fs";
import {createHash} from "node:crypto";
const g=import.meta.dir+"/🗑️generated";
const stage="house-paid-doors-wc-and-ifc2x3-closing-1404-delta";
const h=b=>createHash("sha256").update(b).digest("hex");
async function exact(path,digest){
 const s=await Bun.file(g+"/"+path).text();
 if(h(s)!==digest)throw Error("unbound source "+path);
 return s;
}
function replace(source,old,next){
 if(source.split(old).length!==2)throw Error("conflicting splice "+old);
 return source.replace(old,()=>next);
}
const prior="house-paid-living-window-and-door-source-1402-delta";
const rows=JSON.parse(await exact(prior+"/updates.json","9724e2e6bfbd5378f5c1862d8899c0afd51fefbf99b0893ce7bd55c8e39a2ee3"));
const [path,live,,previous]=rows.find(x=>x[0].endsWith("/📤️export/🏗️ifc/🦀️.rs"));
let s=await exact(prior+"/objects/"+previous,previous);
const closing=JSON.parse(await exact("house-ifc2x3-fifth-curved-closing-fixture-1358-delta/updates.json","efe86993230256eab3d3f47bfa4f174231c90d5349206ff594f45ab121917406"))[0];
if(closing[0]!==path||closing[1]!==live)throw Error("closing root differs");
const base=await exact("house-ifc2x3-fifth-curved-inner-trim-fixture-1358-delta/objects/"+closing[2],closing[2]);
const close=await exact("house-ifc2x3-fifth-curved-closing-fixture-1358-delta/objects/"+closing[3],closing[3]);
const closeAnchor="close_column!(fifth_inner_trim);";
const start=base.indexOf(closeAnchor);
const end=close.indexOf(closeAnchor);
if(start<0||end<=start||close.slice(0,start)!==base.slice(0,start)||close.slice(end)!==base.slice(start))throw Error("closing fixture is not a single splice");
s=replace(s,closeAnchor,close.slice(start,end)+closeAnchor);
let door=await exact("house-living-patio-wc-door-authoring-fixture-snippet.rs","f85da95c0c23a0c1209663855806da8c5f9fa858df929e33179c3ced1d8da1dc");
door=replace(door,"retire_sweep_states!(previous_living_door);","");
const windowStart=s.indexOf("let mut living_window_authoring = {");
const anchor="retire_sweep_states!(living_window_authoring);";
const windowEnd=s.indexOf(anchor,windowStart);
if(windowStart<0||windowEnd<=windowStart)throw Error("living window fixture missing");
let wc=s.slice(windowStart,windowEnd).trim().replaceAll("living window","WC window").replaceAll("living_window_authoring","wc_window_authoring");
wc=replace(wc,"(16,16,5280)","(20,15,5294)");
wc=replace(wc,"IfcNewWindowAuthoringPredecessor::New(previous_later_window.as_ref().unwrap())","IfcNewWindowAuthoringPredecessor::Door(previous_living_door.as_ref().unwrap())");
s=replace(s,anchor,door+wc+"\nretire_sweep_states!(wc_window_authoring,previous_living_door);\n"+anchor);
const d=h(s),out=g+"/"+stage;
mkdirSync(out+"/objects",{recursive:true});
writeFileSync(out+"/objects/"+d,s,{flag:"wx"});
const manifest=JSON.stringify([[path,live,previous,d]]);
writeFileSync(out+"/updates.json",manifest,{flag:"wx"});
console.log(JSON.stringify({stage,manifest:h(manifest),previous,d}));