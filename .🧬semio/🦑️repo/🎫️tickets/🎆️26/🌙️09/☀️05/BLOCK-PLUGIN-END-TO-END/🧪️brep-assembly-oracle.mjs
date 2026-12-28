import assert from "node:assert/strict";
import Ajv from "ajv";
import { Vector3 } from "three";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const dir=dirname(fileURLToPath(import.meta.url));
const fixture=JSON.parse(readFileSync(join(dir,"🧫️brep-edge-reservations.json"),"utf8"));
assert.ok(new Ajv().validate(JSON.parse(readFileSync(join(dir,"🧬️brep-edge-reservations.schema.json"),"utf8")),fixture));
const tetra=JSON.parse(readFileSync("✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-solid/🔣️.json","utf8"));
const delta=(points,face)=>{
  const [a,b,c]=face.vertices.map(i=>new Vector3(...points[i]).sub(new Vector3(...points[0])));
  return a.dot(b.cross(c));
};
function begin(holder,source,admitted){
  if(!admitted)return null;
  if(!holder.body||!holder.rings)throw Error("missing-owner");
  const body=holder.body,rings=holder.rings;holder.body=null;holder.rings=null;
  let face=0,sum=0,cancelled=false,taken=false;
  return {
    step(granted){if(cancelled||taken)throw Error("unavailable");if(!granted||face===4)return false;const next=sum+delta(source.vertices,source.faces[face]);if(!Number.isFinite(next)||(face===3&&next<=0))throw Error("invalid-volume");sum=next;face++;return true},
    take(){if(cancelled||taken||face!==4)throw Error("unavailable");taken=true;return {body,rings,signedSixVolume:sum}},
    cancel(){cancelled=true},
    retire(){if(taken)throw Error("transferred");taken=true;return {body,rings}}
  };
}
const source={vertices:tetra.topology.vertices,faces:tetra.topology.faces};
const body={id:"original-body"},rings={id:"validated-rings"},holder={body,rings};
assert.equal(begin(holder,source,false),null);assert.equal(holder.body,body);assert.equal(holder.rings,rings);
const job=begin(holder,source,true);assert.equal(holder.body,null);assert.equal(holder.rings,null);
assert.equal(job.step(false),false);assert.throws(()=>job.take(),/unavailable/);
for(let i=0;i<4;i++)assert.equal(job.step(true),true);
const done=job.take();assert.equal(done.body,body);assert.equal(done.rings,rings);assert.equal(done.signedSixVolume,fixture.assembly.signedSixVolume);
for(let n=0;n<=4;n++){const h={body,rings},work=begin(h,source,true);for(let i=0;i<n;i++)work.step(true);work.cancel();assert.throws(()=>work.take(),/unavailable/);const retired=work.retire();assert.equal(retired.body,body);assert.equal(retired.rings,rings)}
for(const bad of [{vertices:tetra.topology.coplanarVertices,faces:source.faces},{vertices:source.vertices,faces:source.faces.map((f,i)=>i===3?{...f,vertices:[f.vertices[0],f.vertices[2],f.vertices[1]]}:f)}]){
  const h={body,rings},work=begin(h,bad,true);assert.throws(()=>{for(let i=0;i<4;i++)work.step(true)},/invalid-volume/);assert.throws(()=>work.take(),/unavailable/);assert.equal(work.retire().body,body);
}
assert.equal(tetra.topology.faces.reduce((sum,f)=>sum+delta(tetra.topology.coplanarVertices,f),0),fixture.assembly.coplanarSixVolume);
console.log("Three.js positive signed volume, zero/inverted refusal and failure-atomic ownership: passed");
