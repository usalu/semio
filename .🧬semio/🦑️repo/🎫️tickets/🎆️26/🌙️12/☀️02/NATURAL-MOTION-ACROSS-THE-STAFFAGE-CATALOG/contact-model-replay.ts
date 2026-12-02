/** 🧊 Compare native public foot contacts and exported 1:50 skeletal frames with independent three.js transforms. */
import {readFileSync} from "node:fs";import {join} from "node:path";import {Vector3,Matrix4} from "three";import {requests} from "./contact-rendition-replay";
import {evaluateDrawing} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import {frameTimes,modelOf,modelNodePoseOf} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🟦️.ts";
import {poseModel} from "../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
let boneChecks=0,anchorChecks=0,maxMatrixError=0,maxAnchorError=0,clipCount=0;
for(const [folder,clips] of requests){
 const a=JSON.parse(readFileSync(join(folder,"🔣️.json"),"utf8")).asset;
 if(process.argv.length>2&&!process.argv.slice(2).includes(a.id))continue;
 const space=process.argv.includes("--world")?"world":"actor";
 const doc=await modelOf(a,{style:"realistic",scale:50,view:"light-solid",clips,poses:[],clipSpace:space});
 for(const id of clips){
  const c=a.clips.find(x=>x.id===id),times=frameTimes(c);clipCount++;
  for(const frac of [.03,.28,.64,.97]){
   const timeS=times[Math.floor((times.length-1)*frac)],q=evaluateDrawing(a,{kind:"clip",clip:id,timeS,space}),replay=poseModel(doc,{animation:id,timeS,...(c.loop&&a.thermal.respiration?.motion.length?{nodes:modelNodePoseOf(q)}:{})});
   if(replay.issues.length)throw Error(JSON.stringify(replay.issues));
   for(const bone of a.rig.bones){const {o,u,v,w}=q.bones[bone.id].frame,m=new Matrix4().makeBasis(new Vector3(u.z,u.y,u.x),new Vector3(v.z,v.y,v.x),new Vector3(-w.z,-w.y,-w.x)).setPosition(o.z,o.y,o.x);maxMatrixError=Math.max(maxMatrixError,...m.elements.map((n,i)=>Math.abs(n-replay.world[bone.id][i])));boneChecks++;}
  }
  let worst=0,height=0;for(const span of c.contacts.filter(s=>/^(heel|ball|contact)-[lr]$/.test(s.anchor))){const anc=a.anchors.find(x=>x.id===span.anchor);let start;
   for(let j=0;j<=96;j++){const timeS=Math.min(span.toS-1e-8,span.fromS+j/96*(span.toS-span.fromS)),q=evaluateDrawing(a,{kind:"clip",clip:id,timeS}),{o,u,v,w}=q.bones[anc.bone].frame,m=new Matrix4().makeBasis(new Vector3(u.x,u.y,u.z),new Vector3(v.x,v.y,v.z),new Vector3(w.x,w.y,w.z)).setPosition(o.x,o.y,o.z),p=new Vector3(anc.x,anc.y,anc.z??0).applyMatrix4(m),v0=q.anchors[anc.id];start??=p;worst=Math.max(worst,Math.hypot(p.x-start.x,p.z-start.z));height=Math.max(height,Math.abs(p.y));maxAnchorError=Math.max(maxAnchorError,p.distanceTo(new Vector3(v0.at.x,v0.at.y,v0.z)));anchorChecks++;}
  }
  if(height>.007||worst>.007)throw Error(a.id+"/"+id+" contact slip "+worst+" height "+height);
  console.log(a.id,id,"feet mm",+(worst*1000).toFixed(2),+(height*1000).toFixed(2));
 }
}
console.log({clipCount,boneChecks,anchorChecks,maxMatrixError,maxAnchorError});if(maxMatrixError>1e-8||maxAnchorError>1e-9)process.exitCode=1;