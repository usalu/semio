/** 🧊️ Replays each staffage asset's neutral model at exported animation frame times. */
import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { Matrix4, Vector3 } from "three";
import type { Asset } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { evaluateDrawing } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { frameTimes, modelNodePoseOf, modelOf } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🟦️.ts";
import { poseModel } from "../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";

const staffage = resolve(import.meta.dir, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const out = join(import.meta.dir, "🗑️generated");
const catalog = join(staffage, "🗂️catalog");
const read = (file: string) => JSON.parse(readFileSync(file, "utf8"));
const player=process.argv[2]??"beach-volleyball-player";
if(!["volleyball-player","beach-volleyball-player"].includes(player))throw Error("Expected an indoor or beach volleyball player");
const folder=join(catalog,"👤️humans",player),{asset}=read(join(folder,"🔣️.json"));
const styles=["realistic","aquarell","manga","retro","goofy","futuristic"],scales=[50,100,200,500];
for(const [si,style] of styles.entries()){
 const styling=style==="realistic"?undefined:{style:read(join(catalog,"🎭️styles",style,"🔣️.json")).style,rendition:read(join(folder,"🎭️styles",style,"🔣️.json")).rendition};
 for(const [di,scale] of scales.entries()){
 const clips=asset.clips.filter((c,i)=>(i+si)%scales.length===di);
 const doc=await modelOf(asset,{style,styling,scale,view:"light-solid",poses:[],clips:clips.map(c=>c.id)});let error=0,baked=0,probes=0;
 for(const c of clips){const frames=frameTimes(c);const tests=[0,...c.events.map(e=>e.t),...c.phases.flatMap(p=>[p.fromS,(p.fromS+p.toS)/2,p.toS]),c.durationS];for(const t of new Set(tests.map(t=>frames.reduce((p,n)=>Math.abs(n-t)<Math.abs(p-t)?n:p,0)))){const d=evaluateDrawing(asset,{kind:"clip",clip:c.id,timeS:t}),portable=poseModel(doc,{animation:c.id,timeS:t}),rep=c.loop?poseModel(doc,{animation:c.id,timeS:t,nodes:modelNodePoseOf(d)}):portable;if(rep.issues.length)throw Error(JSON.stringify(rep.issues));for(const id of ["pelvis","chest-wall","abdominal-wall","head","hand-l","hand-r","fingers-r","shank-l","shank-r","foot-l","foot-r"]){const {o,u,v,w}=d.bones[id].frame;
 const m=new Matrix4().makeBasis(new Vector3(u.z,u.y,u.x),new Vector3(v.z,v.y,v.x),new Vector3(-w.z,-w.y,-w.x)).setPosition(o.z,o.y,o.x);baked=Math.max(baked,...m.elements.map((n,j)=>Math.abs(n-portable.world[id][j])));error=Math.max(error,...m.elements.map((n,j)=>Math.abs(n-rep.world[id][j])));probes++;}}}
 console.log(style,scale,clips.length,probes,error,baked);if(error>1e-8)process.exitCode=1;}}
