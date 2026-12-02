import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {Matrix4,Vector3} from "three";
import {solveChain} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import {sampleClip} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
import {evaluateDrawing} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
const file=resolve("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/skateboarder/🔣️.json");
const asset=JSON.parse(readFileSync(file,"utf8")).asset;
function point(asset,clip,t,id){
 const q=sampleClip(asset,clip,t),a=asset.anchors.find(x=>x.id===id),{o,u,v,w}=solveChain(asset.rig,q.offsets,q.root)[a.bone].frame;
 return [0,1,2].map(i=>o[i]+u[i]*a.x+v[i]*a.y+w[i]*(a.z??0));
}

import {Quaternion,Ray} from "three";
function gripSurface(asset){
 const triangles=[];
 for(const solid of asset.volumes["50"].body.filter(s=>s.id==="grip-l"||s.id==="grip-r")){
 const rings=solid.sections.map(s=>{const rot=new Quaternion(...s.rotation),at=new Vector3(...s.at);return Array.from({length:24},(_,j)=>new Vector3(s.rx*Math.cos(j*Math.PI/12),s.ry*Math.sin(j*Math.PI/12),0).applyQuaternion(rot).add(at));});
 for(let i=1;i<rings.length;i++)for(let j=0;j<24;j++){const k=(j+1)%24,lo=rings[i-1],hi=rings[i];triangles.push([lo[j],hi[j],hi[k]],[lo[j],hi[k],lo[k]]);}
 }
 return (x,z)=>{const ray=new Ray(new Vector3(x,1,z),new Vector3(0,-1,0)),hit=new Vector3();let y=-Infinity;for(const [a,b,c] of triangles)if(ray.intersectTriangle(a,b,c,false,hit))y=Math.max(hit.y,y);return y;};
}
const c=asset.clips.find(c=>c.id==="push-cycle"),grip=gripSurface(asset),r=asset.rig.bones.find(b=>b.id==="wheel-r").lengthM,D=c.durationS,v=c.inPlaceVelocity?.forwardMS??0,span=c.contacts.find(s=>s.anchor==="contact-r");
const f0=point(asset,c,0,"contact-r");let pushSlip=0,pushHeight=0,road=0,rim=0,frontGap=0,backGap=0;for(let i=0;i<=400;i++){const t=2*D*i/400,q=sampleClip(asset,c,t),frames=solveChain(asset.rig,q.offsets,q.root),f=frames.board.frame,cycle=t%D,local=(id)=>{const world=point(asset,c,t,id);return [f.u,f.v,f.w].map(axis=>axis.reduce((sum,n,j)=>sum+n*(world[j]-f.o[j]),0));};
for(const side of ["l","r"]){const toe=local("contact-"+side),heel=local("heel-"+side);if(side==="l"||cycle>=1.1&&cycle<=1.6)for(const u of [.25,.75]){const p=toe.map((x,j)=>u*x+(1-u)*heel[j]),diff=Math.abs(p[1]-grip(p[0],p[2]));if(side==="l")frontGap=Math.max(frontGap,diff);else backGap=Math.max(backGap,diff);}}
if(cycle<=span.toS){const p=point(asset,c,t,"contact-r");pushSlip=Math.max(pushSlip,Math.hypot(p[0]+v*cycle-f0[0],p[2]-f0[2]));pushHeight=Math.max(pushHeight,Math.abs(p[1]));}
for(const id of ["wheel-fl-contact","wheel-fr-contact","wheel-rl-contact","wheel-rr-contact"])road=Math.max(road,Math.abs(point(asset,c,t,id)[1]));for(const id of ["wheel-f","wheel-r"])rim=Math.max(rim,Math.abs(q.offsets[id].angleDeg*Math.PI/180*r+v*t));}
let worldSlip=0,worldAdvanceError=0;
for(let lap=0;lap<3;lap++){
 const start=evaluateDrawing(asset,{kind:"clip",clip:c.id,timeS:lap*D,space:"world"}).anchors["contact-r"];
 worldAdvanceError=Math.max(worldAdvanceError,Math.abs(start.at.x-f0[0]-lap*D*v));
 for(let sample=0;sample<=50;sample++){
  const t=lap*D+span.fromS+(span.toS-span.fromS)*sample/50;
  const foot=evaluateDrawing(asset,{kind:"clip",clip:c.id,timeS:t,space:"world"}).anchors["contact-r"];
  worldSlip=Math.max(worldSlip,Math.hypot(foot.at.x-start.at.x,foot.z-start.z));
 }
}
console.log({pushSlip,pushHeight,road,rim,frontGap,backGap,worldSlip,worldAdvanceError,v});if(worldSlip>.003||worldAdvanceError>.000001||!c.inPlaceVelocity||pushSlip>.003||pushHeight>.002||road>.002||rim>.00015||frontGap>.004||backGap>.004)process.exitCode=1;
