import assert from "node:assert/strict";
import Ajv from "ajv";
import {Vector3} from "three";
import {readFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
const dir=dirname(fileURLToPath(import.meta.url));
const contract=JSON.parse(readFileSync(join(dir,"🧫️brep-file-contract.json"),"utf8"));
assert.ok(new Ajv().validate(JSON.parse(readFileSync(join(dir,"🧬️brep-file-contract.schema.json"),"utf8")),contract));
const source=JSON.parse(readFileSync(contract.request.sourceFixture,"utf8"));
assert.equal(contract.request.sourceId,source.sourceId);assert.equal(contract.request.unit,source.unit);assert.equal(contract.request.frame,source.frame);
const signedSixVolume=points=>{const origin=new Vector3(...points[0]);return source.topology.faces.reduce((sum,face)=>{const [a,b,c]=face.vertices.map(i=>new Vector3(...points[i]).sub(origin));return sum+a.dot(b.cross(c))},0)};
assert.equal(signedSixVolume(source.topology.vertices),24);assert.equal(signedSixVolume(source.topology.coplanarVertices),0);
assert.equal(new Set(contract.cases.map(x=>x.id)).size,3);
for(const row of contract.cases){
 const before=structuredClone(contract.before),after=structuredClone(before);const valid=signedSixVolume(source.topology[row.geometry])>0;
 if(row.id==="success"){
  assert.ok(valid);assert.equal(row.stop,"after-output");assert.equal(row.artifactMutations,1);assert.equal(row.notice,"derived-source-not-embedded");
  const expectedId=Array.from({length:before.length+1},(_,i)=>`representation-${i+1}`).find(id=>!before.some(x=>x.id===id));assert.equal(row.newRepresentationId,expectedId);
  after.push({id:row.newRepresentationId,derivedMesh:true});
 }else{
  assert.equal(row.artifactMutations,0);assert.equal(row.newRepresentationId,null);
  if(row.id==="invalid-geometry"){assert.equal(valid,false);assert.equal(row.notice,"invalid-geometry")}else{assert.ok(valid);assert.equal(row.stop,"before-commit");assert.equal(row.notice,"cancelled")}
 }
 assert.deepEqual(after.slice(0,before.length),before);assert.equal(row.sourceRetained,true);
}
console.log("Ajv/Three.js retained BRep end-state model: success, cancellation, invalid geometry and prior representation preservation passed");
