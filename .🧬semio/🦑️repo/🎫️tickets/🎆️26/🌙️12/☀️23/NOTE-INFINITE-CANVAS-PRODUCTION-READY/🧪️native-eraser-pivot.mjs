import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";
import Ajv from "ajv";
import { Vector3 } from "three";
const fixtureRoot="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🖊️ink-and-marquee-hosts";
const law=JSON.parse(await readFile(resolve(fixtureRoot,"eraser-pivot.json"),"utf8"));
const schema=JSON.parse(await readFile(resolve(fixtureRoot,"eraser-pivot.schema.json"),"utf8"));
const validate=new Ajv().compile(schema);assert.ok(validate(law),JSON.stringify(validate.errors));
const root="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost";
const {eraseInkStrokePointsInItem}=await import(pathToFileURL(resolve(root,"📐️ink-geometry/🟦️.ts")).href);
const source={id:"source",name:"Ink",kind:"stroke",x:law.origin[0],y:law.origin[1],width:1,height:1,points:law.points,rotation:law.rotation,strokeWidth:3,color:[0,0,0,1],locked:false,visible:true};
const axis=new Vector3(0,0,1);
function world(origin,points,angle,point){const xs=points.map(p=>p[0]),ys=points.map(p=>p[1]);const loX=Math.min(...xs),loY=Math.min(...ys);const cx=origin[0]+loX+Math.max(1,Math.max(...xs)-loX)/2,cy=origin[1]+loY+Math.max(1,Math.max(...ys)-loY)/2;const p=new Vector3(origin[0]+point[0]-cx,origin[1]+point[1]-cy,0).applyAxisAngle(axis,angle*Math.PI/180);return [cx+p.x,cy+p.y];}
const near=(a,b)=>assert.ok(Math.hypot(a[0]-b[0],a[1]-b[1])<1e-8,`${a} != ${b}`);
near(world(law.origin,law.points,law.rotation,[50,0]),law.worldCenter);
near([law.origin[0]+50,law.origin[1]],law.nativeUnrotatedCenter);
const actual=eraseInkStrokePointsInItem(source,...law.worldCenter,law.radius);assert.equal(actual.length,law.fragments.length);
for(let i=0;i<actual.length;i++){const f=actual[i],want=law.fragments[i];near([f.x,f.y],want.origin);assert.deepEqual(f.points,want.points);assert.equal(f.rotation,law.rotation);assert.equal(f.strokeWidth,source.strokeWidth);for(const point of f.points)near(world(law.origin,law.points,law.rotation,point),world(want.origin,want.points,law.rotation,point));}
console.log("Native pivot vector agrees with browser helper and independent Three.js world geometry; native not run.");
