import {readFileSync} from "node:fs";
import {strict as assert} from "node:assert";
import {Vector2,Vector3,ShapeUtils} from "three";
import clipping from "polygon-clipping";
import Ajv from "ajv";
const input=JSON.parse(readFileSync(new URL("./door-planar-cases.json",import.meta.url),"utf8"));
const schema=JSON.parse(readFileSync(new URL("./door-planar-cases.schema.json",import.meta.url),"utf8"));
assert.ok(new Ajv({strict:false}).validate(schema,input));
const {cases,frames}=input;
const polygon=(p:number[][])=>[[...p,[...p[0]!]]];
const area=(multi:any)=>multi.reduce((s:number,p:number[][][])=>s+p.reduce((a:number,r:number[][],i:number)=>a+(i? -1:1)*Math.abs(ShapeUtils.area(r.map(([x,y])=>new Vector2(x,y)))),0),0);
for(const c of cases){const a=polygon(c.a),b=polygon(c.b);assert.equal(area(clipping.difference(b as any,a as any))<1e-8,c.contains,c.name+" contains");assert.equal(area(clipping.intersection(a as any,b as any))>1e-8,c.overlap,c.name+" overlap")}
console.log(`Polygon-clipping checked ${cases.length} neutral planar predicate cases`);

for(const c of frames){
 const host=c.host.map((v:number[])=>new Vector3(v[0],v[1],v[2])),origin=host[0]!,normal=new Vector3().crossVectors(host[1]!.clone().sub(origin),host[2]!.clone().sub(origin)).normalize(),u=Math.abs(normal.z)>.99?new Vector3(1,0,0):new Vector3(-normal.y,normal.x,0).normalize(),v=new Vector3().crossVectors(normal,u),xy=host.map((p:Vector3)=>[p.clone().sub(origin).dot(u),p.clone().sub(origin).dot(v)]),min=Math.min(...xy.map((p:number[])=>p[0]!)),max=Math.max(...xy.map((p:number[])=>p[0]!)),bottom=Math.min(...xy.map((p:number[])=>p[1]!))+c.sill,center=min+(c.index+.5)*(max-min)/c.count,width=c.area/Math.max(c.height,.001);
 const actual=[[center-width/2,bottom],[center+width/2,bottom],[center+width/2,bottom+c.height],[center-width/2,bottom+c.height]].map(([x,y])=>origin.clone().addScaledVector(u,x!).addScaledVector(v,y!).toArray().map(n=>Math.abs(n)<1e-12?0:n));
 assert.deepEqual(actual,c.expected,c.name);
}
console.log(`Three.js checked ${frames.length} derived bay frames`);
