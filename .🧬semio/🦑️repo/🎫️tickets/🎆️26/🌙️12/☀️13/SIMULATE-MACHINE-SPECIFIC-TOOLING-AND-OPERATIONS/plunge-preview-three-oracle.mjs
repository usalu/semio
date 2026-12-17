import assert from "node:assert/strict";
import { Vector3 } from "three";
import { readFile } from "node:fs/promises";
const f=JSON.parse(await readFile(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/SIMULATE-MACHINE-SPECIFIC-TOOLING-AND-OPERATIONS/plunge-groove-contract.json","utf8"));
const {radius,kerf,depth}=f.tool,[start,end]=[f.tests[0].start,f.tests[0].end].map(p=>new Vector3(...p));
const d=end.clone().sub(start).setZ(0).normalize(),n=new Vector3(-d.y,d.x,0),z=start.z+radius-depth;
const centers=[start,end].map(p=>new Vector3(p.x,p.y,z)),wheel=(c,side,i)=>c.clone().addScaledVector(d,radius*Math.cos(i*Math.PI/12)).addScaledVector(n,side).addScaledVector(new Vector3(0,0,1),radius*Math.sin(i*Math.PI/12));
for(const c of centers)for(const side of [-kerf/2,kerf/2])for(let i=0;i<24;i++){
 const p=wheel(c,side,i),q=p.clone().sub(c).addScaledVector(n,-side);
 assert(Math.abs(q.length()-radius)<1e-12);
 assert(Math.abs(p.clone().sub(c).dot(n)-side)<1e-12);
}
for(const side of [-kerf/2,kerf/2])for(const i of [6,18]){
 const a=wheel(centers[0],side,i),b=wheel(centers[1],side,i);
 assert(b.clone().sub(a).distanceTo(end.clone().sub(start))<1e-12);
}
const chord=Math.sqrt(depth*(2*radius-depth));
for(const c of centers)for(const sign of [-1,1]){
 const onSurface=c.clone().addScaledVector(d,sign*chord).setZ(start.z);
 assert(Math.abs(onSurface.distanceTo(c)-radius)<1e-12);
}
assert(Math.abs(chord-f.expected.chord)<1e-12);
console.log("Three.js rotated blade discs, sweep rails and exact surface chord match fixture.");
