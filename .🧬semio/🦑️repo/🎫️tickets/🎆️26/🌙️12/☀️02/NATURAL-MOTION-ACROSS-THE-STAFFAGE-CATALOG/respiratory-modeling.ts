/** 🫁 Verify breathing surfaces and active support with independent Three.js frame composition. */
import assert from "node:assert/strict";
import { readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { Vector3, Matrix4 } from "three";
import { evaluateDrawing } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
const read = p => JSON.parse(readFileSync(p, "utf8"));
const cat = resolve("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog");
const manifest = read(join(cat,"🔣️.json"));
const rows = [];
const vectors = read(join(import.meta.dir,"respiratory-modeling-vectors.json"));
function frame(b) {
  const {o,u,v,w}=b.frame;
  const vec = q => new Vector3(q.x,q.y,q.z);
  return new Matrix4().makeBasis(vec(u),vec(v),vec(w)).setPosition(vec(o));
}
for (const [id,vec] of Object.entries(vectors)) {
  const catId=manifest.entries.find(e=>e.id===id).category;
  const folder=join(cat,manifest.categories.find(e=>e.id===catId).folder,id);
  const a=read(join(folder,"🔣️.json")).asset;
  const base=structuredClone(a);base.thermal.respiration.motion=[];
  const walls=new Set(a.thermal.respiration.motion.map(m=>m.bone));
  let delta=0, wallError=0, travel=0, projections=0, volumes=0, occluded=0;
  for(const w of walls) {
    const b=a.rig.bones.find(b=>b.id===w);
    assert(b.joint.type==="prismatic" && !b.mass && b.surfaceOnly && b.lengthM===a.rig.bones.find(p=>p.id===b.parent).lengthM);
    assert(!a.rig.bones.some(b=>b.parent===w) && !a.anchors.some(p=>p.bone===w));
  }
  for(const [clip,anchor,timeS] of vec.contacts) {
    const at={kind:"clip",clip,timeS};
    const live=evaluateDrawing(a,at), still=evaluateDrawing(base,at);
    const p=a.anchors.find(p=>p.id===anchor);
    const ref=new Vector3(p.x,p.y,p.z??0).applyMatrix4(frame(still.bones[p.bone]));
    const out=live.anchors[anchor];delta=Math.max(delta,ref.distanceTo(new Vector3(out.at.x,out.at.y,out.z)));
    for(const w of walls){
      const b=live.bones[w],parent=a.rig.bones.find(b=>b.id===w).parent;
      const model=frame(still.bones[parent]).multiply(new Matrix4().makeTranslation(0,b.offset.dy,0));
      wallError=Math.max(wallError,...frame(b).elements.map((n,i)=>Math.abs(n-model.elements[i])));
      travel=Math.max(travel,Math.abs(b.offset.dy));
    }
  }
  for(const r of [a,...readdirSync(join(folder,"🎭️styles")).map(style=>read(join(folder,"🎭️styles",style,"🔣️.json")).rendition)]) {
    const check = s => {
      if(s.solid?.axisBone && walls.has(s.bone)) assert(a.rig.bones.some(b=>b.id===s.solid.axisBone));
      return walls.has(s.bone);
    };
    for(const vol of Object.values(r.volumes)) if(vol.body?.length) {
      assert(vol.body.some(check),id+" "+(r.style??"neutral")+" "+vol.denominator+" volume");
      volumes++;
    }
    for(const rep of Object.values(r.representations)) for(const [view,shapes] of Object.entries(rep.geometry??{})) if(shapes.length){
      if(shapes.some(check)) projections++;
      else if(id==="sleeping-person" && !r.style && view==="front") occluded++;
      else throw Error([id,r.style,rep.denominator,view].join("/"));
    }
  }
  assert(delta<1e-8 && wallError<1e-8 && travel>0,id+" "+JSON.stringify({delta,wallError,travel}));
  rows.push({id,contacts:vec.contacts.length,before:vec.beforeMaxM,delta,wallError,travel,projections,volumes,occluded});
  console.log(id,delta,travel);
}
writeFileSync(join(import.meta.dir,"🗑️generated","respiratory-modeling-results.json"),JSON.stringify(rows));