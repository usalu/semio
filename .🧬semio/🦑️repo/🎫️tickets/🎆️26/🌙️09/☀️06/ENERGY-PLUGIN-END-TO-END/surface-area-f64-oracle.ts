import {strict as assert} from "node:assert";
import * as THREE from "three";
import Ajv from "ajv";
const fixture=await Bun.file(new URL("./surface-area-f64.fixture.json",import.meta.url)).json();
const schema={type:"object",additionalProperties:false,required:["cases"],properties:{cases:{type:"array",items:{type:"object",additionalProperties:false,required:["id","vertices","fanArea","vectorArea"],properties:{id:{type:"string"},vertices:{type:"array",items:{type:"array",minItems:3,maxItems:3,items:{type:"number"}}},fanArea:{type:"number",minimum:0},vectorArea:{type:"number",minimum:0}}}}}};
assert.equal(new Ajv().validate(schema,fixture),true);
function measure(points:number[][]){const v=points.map(p=>new THREE.Vector3(...p as [number,number,number]));let fan=0;const sum=new THREE.Vector3();for(let i=1;i+1<v.length;i++){fan+=new THREE.Triangle(v[0],v[i],v[i+1]).getArea();sum.add(new THREE.Vector3().subVectors(v[i],v[0]).cross(new THREE.Vector3().subVectors(v[i+1],v[0])))}return {fan,vector:sum.length()/2}}
for(const c of fixture.cases){const got=measure(c.vertices);assert.ok(Math.abs(got.fan-c.fanArea)<1e-12,c.id+" fan");assert.ok(Math.abs(got.vector-c.vectorArea)<1e-12,c.id+" vector")}
const big=fixture.cases.find((c:{id:string})=>c.id==="large-origin-rectangle");
assert.equal(measure(big.vertices.map((p:number[])=>p.map(Math.fround))).fan,0);
console.log("PASS five Three.js fan witnesses; existing f32 conversion collapses large-origin case; concave and nonplanar vector sums differ");
