/** 🫁 The torso walls carry breathing while planted limbs retain the authored pose. */
import assert from "node:assert/strict";
import {readFileSync,readdirSync} from "node:fs";
import {resolve,join} from "node:path";
import {Vector3} from "three";
import {evaluateDrawing} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import {sampleClip} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
import {solveChain} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
const dir=resolve("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans");
const read=p=>JSON.parse(readFileSync(p,"utf8"));
for(const id of ["volleyball-player","beach-volleyball-player"]){const folder=join(dir,id),{asset}=read(join(folder,"🔣️.json")),r=asset.thermal.respiration;
 for(const id of ["chest-wall","abdominal-wall"]){const b=asset.rig.bones.find(b=>b.id===id),parent=asset.rig.bones.find(p=>p.id===b.parent);assert(b.surfaceOnly&&b.lengthM===parent.lengthM&&!b.mass);}
 const limits={"chest-wall":0,"abdominal-wall":0};let mismatch=0;
 for(const cid of ["ready-stance","walk","pancake","sprawl"]){const c=asset.clips.find(c=>c.id===cid);for(let i=0;i<31;i++){
 const t=c.durationS*i/30,d=evaluateDrawing(asset,{kind:"clip",clip:cid,timeS:t}),q=sampleClip(asset,c,t),f=solveChain(asset.rig,q.offsets,q.root);
 for(const a of asset.anchors.filter(a=>q.contacts.includes(a.id))){const raw=f[a.bone].frame,draw=d.bones[a.bone].frame;const expected=new Vector3(...[0,1,2].map(j=>raw.o[j]+raw.u[j]*a.x+raw.v[j]*a.y+raw.w[j]*(a.z??0)));const o=draw.o;const actual=new Vector3(o.x+draw.u.x*a.x+draw.v.x*a.y+draw.w.x*(a.z??0),o.y+draw.u.y*a.x+draw.v.y*a.y+draw.w.y*(a.z??0),o.z+draw.u.z*a.x+draw.v.z*a.y+draw.w.z*(a.z??0));mismatch=Math.max(mismatch,expected.distanceTo(actual));}
 for(const [b] of Object.entries(limits))if(d.bones[b])limits[b]=Math.max(limits[b],Math.abs(d.bones[b].offset.dy));
 }}console.log(id,{mismatch,...limits});assert(mismatch<1e-8,"breathing must preserve active contact placement");assert(limits["chest-wall"]>.004&&limits["abdominal-wall"]>.003);
 for(const p of [asset,...readdirSync(join(folder,"🎭️styles")).map(style=>read(join(folder,"🎭️styles",style,"🔣️.json")).rendition)])for(const scale of ["50","100","200","500"]){assert(p.volumes[scale].body.some(b=>b.bone==="chest-wall"));for(const view of ["elevation","front","plan"])assert(p.representations[scale].geometry[view].some(b=>b.bone==="chest-wall"));}
 assert(r.patterns.every(p=>p.rateBpm>0&&p.tidalVolumeL>0));assert(asset.thermal.emitters.some(e=>e.id===r.noseEmitter)&&asset.thermal.emitters.some(e=>e.id===r.mouthEmitter));
}
