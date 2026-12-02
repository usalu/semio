/** 🧊️ Replays the suitcase wheel at every exported frame across each scale and style. */
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { Matrix4, Vector3 } from "three";
import { evaluateDrawing } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { frameTimes, modelNodePoseOf, modelOf } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🟦️.ts";
import { poseModel } from "../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";

const staffage = resolve(import.meta.dir, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const catalog = join(staffage, "🗂️catalog");
const read = (file: string) => JSON.parse(readFileSync(file, "utf8"));
const folder=join(catalog,"👤️humans","traveller-with-rolling-suitcase"),{asset}=read(join(folder,"🔣️.json"));
const styles=["realistic","aquarell","manga","retro","goofy","futuristic"],scales=[50,100,200,500];
for(const [si,style] of styles.entries()){if(process.argv[2]&&process.argv[2]!==style)continue;
 const styling=style==="realistic"?undefined:{style:read(join(catalog,"🎭️styles",style,"🔣️.json")).style,rendition:read(join(folder,"🎭️styles",style,"🔣️.json")).rendition};
 for(const [di,scale] of scales.entries()){
 const clips=asset.clips.filter(c=>["pull-walk","tilt-and-go"].includes(c.id));
 const doc=await modelOf(asset,{style,styling,scale,view:"light-solid",poses:[],clips:clips.map(c=>c.id)});let error=0,baked=0,probes=0;
 for(const c of clips){const frames=frameTimes(c);const tests=frames;for(const t of new Set(tests.map(t=>frames.reduce((p,n)=>Math.abs(n-t)<Math.abs(p-t)?n:p,0)))){const d=evaluateDrawing(asset,{kind:"clip",clip:c.id,timeS:t}),portable=poseModel(doc,{animation:c.id,timeS:t}),rep=c.loop?poseModel(doc,{animation:c.id,timeS:t,nodes:modelNodePoseOf(d)}):portable;if(rep.issues.length)throw Error(JSON.stringify(rep.issues));for(const id of ["case-wheels","suitcase","case-slide","case-lift","pelvis","head","hand-l","hand-r"]){const {o,u,v,w}=d.bones[id].frame;
 const m=new Matrix4().makeBasis(new Vector3(u.z,u.y,u.x),new Vector3(v.z,v.y,v.x),new Vector3(-w.z,-w.y,-w.x)).setPosition(o.z,o.y,o.x);baked=Math.max(baked,...m.elements.map((n,j)=>Math.abs(n-portable.world[id][j])));error=Math.max(error,...m.elements.map((n,j)=>Math.abs(n-rep.world[id][j])));probes++;}}}
 for(const c of clips){const frames=frameTimes(c);let previous,first,turn=0,travelError=0;const radius=asset.rig.bones.find(b=>b.id==="case-wheels").lengthM;
 for(const t of frames){const m=poseModel(doc,{animation:c.id,timeS:t}).world["case-wheels"],now={angle:Math.atan2(m[1],m[2]),x:m[14]};if(!first)first=now;if(previous)turn+=Math.atan2(Math.sin(now.angle-previous.angle),Math.cos(now.angle-previous.angle));travelError=Math.max(travelError,Math.abs(now.x-first.x+radius*turn));previous=now;}
 console.log(style,scale,c.id,probes,error,baked,travelError,turn/(2*Math.PI));const expected=c.id==="pull-walk"?-5:1.22176/(2*Math.PI*radius);if(travelError>.0003||Math.abs(turn/(2*Math.PI)-expected)>.0005)process.exitCode=1;}if(error>1e-8)process.exitCode=1;}}
