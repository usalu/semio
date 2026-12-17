import assert from "node:assert/strict";
import { Vector3, Box3 } from "three";
import { readFile } from "node:fs/promises";
const f=JSON.parse(await readFile(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/SIMULATE-MACHINE-SPECIFIC-TOOLING-AND-OPERATIONS/diamond-wire-square-cut.json","utf8"));
const s=f.rig.station,t=f.rig.returnX,r=f.rig.guidePitchRadius,R=f.rig.drivePitchRadius,w=f.rig.wireDiameter/2,[g0,g1]=f.rig.guideY;
assert(r>w&&R>w&&t-s>r+Math.max(r,R)&&g1>g0-r+R);
const centers=[[s+r,g0,r],[s+r,g1,r],[t-r,g1,r],[t-R,g0-r+R,R]];
const points=[
 [[s,g0],[s+r,g0-r]],
 [[s,g1],[s+r,g1+r]],
 [[t,g1],[t-r,g1+r]],
 [[t,g0-r+R],[t-R,g0-r]],
];
for(let i=0;i<4;i++){
 const [x,y,rad]=centers[i];
 for(let j=0;j<2;j++){
  const p=new Vector3(...points[i][j],0),c=new Vector3(x,y,0),normal=p.clone().sub(c),tangent=j===0?new Vector3(0,1,0):new Vector3(1,0,0);
  assert(Math.abs(normal.length()-rad)<1e-12 && Math.abs(normal.dot(tangent))<1e-12);
 }
}
const stock=new Box3(new Vector3(...f.stock.min),new Vector3(...f.stock.max));
const swept=centers.map(([x,y,pitch],i)=>{const a=pitch+w,half=(i===3?f.rig.driveWidth:f.rig.guideWidth)/2;return new Box3(new Vector3(x-a,y-a,f.rig.finishZ-half),new Vector3(x+a,y+a,f.rig.approachZ+half));});
for(const box of swept)assert(!box.intersectsBox(stock));
const railClearance=Math.min(-g0-r-w, g1-r-w-f.stock.max[1]);
assert(railClearance>=f.rig.sideClearance-1e-12);
console.log(JSON.stringify({g0,g1,centers,points,railClearance,driveWrapDegrees:90}));
console.log("Three.js four axle-Z wheel tangencies and stock clearance passed.");
