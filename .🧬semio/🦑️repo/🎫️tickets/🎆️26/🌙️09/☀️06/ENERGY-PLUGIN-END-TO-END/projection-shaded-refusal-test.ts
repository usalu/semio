import {Database} from "bun:sqlite";
import {strict as assert} from "node:assert";
import * as THREE from "three";
import Ajv from "ajv";
const fixture=await Bun.file(new URL("./projection-shaded-refusal.fixture.json",import.meta.url)).json();
const schema={type:"object",additionalProperties:false,required:["cases"],properties:{cases:{type:"array",items:{type:"object",additionalProperties:false,required:["id","count","overhang","fin","expected"],properties:{id:{type:"string"},count:{type:"integer",minimum:0},overhang:{type:"number",minimum:0},fin:{type:"number",minimum:0},expected:{enum:["allowed","unsupportedFenestrationProjection"]}}}}}};
assert.equal(new Ajv().validate(schema,fixture),true);
const db=new Database(":memory:");
const query=db.query("SELECT CASE WHEN ?1=3 AND (?2>0 OR ?3>0) THEN 'unsupportedFenestrationProjection' ELSE 'allowed' END AS result");
for(const c of fixture.cases){const row=query.get(c.count,c.overhang,c.fin) as {result:string};assert.equal(row.result,c.expected,c.id)}
const p=[[1,0,1],[3,0,1],[1,0,2]].map(a=>new THREE.Vector3().fromArray(a));
assert.equal(new THREE.Triangle(p[0],p[1],p[2]).getArea(),1);
assert.ok(p.every(v=>v.y===0));
console.log("Six neutral classifications match SQLite; Three.js confirms triangle area and host plane.");
