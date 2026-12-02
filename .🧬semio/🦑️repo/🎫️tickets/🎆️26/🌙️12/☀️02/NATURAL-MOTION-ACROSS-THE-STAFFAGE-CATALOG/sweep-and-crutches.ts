/** 🧹 Checks floor, planted tips and grip contact in native evaluated frames. */
import {readFileSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {Vector3} from "three";
import vectors from "./sweep-and-crutches-vectors.json";
const base=resolve(import.meta.dir,"../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const {evaluateDrawing}=await import(join(base,"🔨️modules/🧮️evaluation/🟦️.ts"));
const read=p=>JSON.parse(readFileSync(p,"utf8"));
const vec=p=>new Vector3(p.x,p.y,p.z);
const results=[];
for(const v of vectors){
 const a=read(join(base,"🗂️catalog/👤️humans",v.asset,"🔣️.json")).asset;
 const c=a.clips.find(c=>c.id===v.clip),frames=[];
 for(let n=0;n<=Math.round(200*c.durationS);n++){
  const t=n/200,s=evaluateDrawing(a,{kind:"clip",clip:c.id,timeS:t});
  const anchors=Object.fromEntries(Object.entries(s.anchors).map(([id,{at,z}])=>[id,new Vector3(at.x,at.y,z)]));
  const broom=s.bones.broom?.frame;
  const offShaft=broom?anchors["grip-l"].clone().sub(vec(broom.o)).cross(vec(broom.u)).length():0;
  frames.push({t,anchors,offShaft});
 }
 const contact=frames.filter(f=>f.t>=v.contact[0]&&f.t<=v.contact[1]),returning=frames.filter(f=>f.t>=v.return[0]&&f.t<=v.return[1]);
 const ids=v.asset==="person-sweeping"?["broom-tip"]:["tip-l","tip-r"];
 const height=Math.max(...contact.flatMap(f=>ids.map(id=>Math.abs(f.anchors[id].y))));
 const clearance=Math.max(...returning.map(f=>Math.min(...ids.map(id=>f.anchors[id].y))));
 const excursion=Math.max(...contact.flatMap(f=>ids.map(id=>f.anchors[id].distanceTo(contact[0].anchors[id]))));
 const grip=Math.max(...frames.map(f=>f.offShaft));
 const stroke=contact.at(-1).anchors[ids[0]].x-contact[0].anchors[ids[0]].x;
 const advance=frames.at(-1).anchors[ids[0]].x-frames[0].anchors[ids[0]].x;
 const early=frames.filter(f=>f.t<=.02);
 const earlyPlant=v.asset==="person-on-crutches"?Math.max(...early.flatMap(f=>ids.map(id=>f.anchors[id].distanceTo(early[0].anchors[id])))):0;
 const feet=v.asset==="person-sweeping"?Math.max(...frames.flatMap(f=>["heel-l","ball-l","heel-r","ball-r"].map(id=>f.anchors[id].distanceTo(frames[0].anchors[id])))):0;
 const resting=v.asset==="person-sweeping"?"idle-breathing":"rest-on-crutches";
 const neutral=evaluateDrawing(a,{kind:"clip",clip:resting,timeS:0});
 let restDrift=0,breath=0;
 for(let k=1;k<=32;k++){
  const state=evaluateDrawing(a,{kind:"clip",clip:resting,timeS:k*.125});
  for(const id of ids){const point=p=>new Vector3(p.at.x,p.at.y,p.z);restDrift=Math.max(restDrift,point(neutral.anchors[id]).distanceTo(point(state.anchors[id])));}
  breath=Math.max(breath,vec(state.bones["chest-wall"].frame.u).distanceTo(vec(neutral.bones["chest-wall"].frame.u)));
 }
 const pass=restDrift<=v.contactTolerance&&breath>.0001&&earlyPlant<=v.contactTolerance&&feet<=v.contactTolerance&&height<=v.contactTolerance&&clearance>=v.minClearance&&(v.asset==="person-sweeping"?(Math.abs(stroke)>=v.minStroke&&grip<=v.shaftTolerance):(excursion<=v.contactTolerance&&advance>=v.minAdvance&&advance<=v.maxAdvance));
 results.push({asset:v.asset,height,clearance,excursion,stroke,grip,advance,earlyPlant,feet,restDrift,breath,pass});
}
console.log(results);
writeFileSync(join(import.meta.dir,"🗑️generated",process.argv[2]==="baseline"?"sweep-and-crutches-before.json":"sweep-and-crutches.json"),JSON.stringify(results,null,2));
if(results.some(r=>!r.pass))process.exitCode=1;