import { readFileSync } from "node:fs";
import { strict as assert } from "node:assert";
import * as THREE from "three";
const data=JSON.parse(readFileSync(new URL("./projection-validity.fixture.json",import.meta.url),"utf8"));
for(const row of data.shadeValues){const value=typeof row.value==="number"?row.value:row.value==="nan"?NaN:Infinity;assert.equal(Number.isFinite(value)&&value>=0,row.valid);}
for(const row of data.polygons){const v=row.vertices.map((p:number[])=>new THREE.Vector3().fromArray(p));const valid=v.length===0||(v.length>=3&&v.every((p:THREE.Vector3)=>Number.isFinite(p.x)&&Number.isFinite(p.y)&&Number.isFinite(p.z)&&Math.abs(p.y)<=1e-8)&&new THREE.Triangle(v[0],v[1],v[2]).getArea()>0);assert.equal(valid,row.valid,row.id);}
console.log("PASS neutral shade and polygon vectors; triangle oracle only");
