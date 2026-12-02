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
const c=asset.clips.find(c=>c.id==="ollie");const centres=t=>{const q=sampleClip(asset,c,t),frames=solveChain(asset.rig,q.offsets,q.root),sum=new Vector3();let mass=0;for(const b of asset.rig.bones){if(!b.mass)continue;const {o,u,v,w}=frames[b.id].frame,m=new Matrix4().set(...[0,1,2].flatMap(i=>[u[i],v[i],w[i],o[i]]),0,0,0,1);sum.addScaledVector(new Vector3(b.mass.comX,b.mass.comY,b.mass.comZ??0).applyMatrix4(m),b.mass.kg);mass+=b.mass.kg;}return sum.divideScalar(mass);};
const flight=c.phases.find(p=>p.id==="flight"),a=flight.fromS,b=flight.toS,first=centres(a),last=centres(b);
let active=0,burial=0,arc=0,side=0,pitch=0,frontSlide=0,footGap=0;
const grip=gripSurface(asset);
let initial=0,respiratoryDeviation=0;
for(let i=0;i<=340;i++){const t=i/200,q=sampleClip(asset,c,t),f=solveChain(asset.rig,q.offsets,q.root).board.frame;
 for(const id of ["wheel-fl-contact","wheel-fr-contact","wheel-rl-contact","wheel-rr-contact","tail"]){const p=point(asset,c,t,id);burial=Math.max(burial,-p[1]);if(c.contacts.some(s=>s.anchor===id&&s.fromS<=t&&s.toS>=t))active=Math.max(active,Math.abs(p[1]));}
 const drawing=evaluateDrawing(asset,{kind:"clip",clip:c.id,timeS:t});
 for(const id of ["contact-l","heel-l","contact-r","heel-r"]){const a=asset.anchors.find(a=>a.id===id),{o,u,v,w}=drawing.bones[a.bone].frame,actual=new Vector3(o.x+u.x*a.x+v.x*a.y+w.x*(a.z??0),o.y+u.y*a.x+v.y*a.y+w.y*(a.z??0),o.z+u.z*a.x+v.z*a.y+w.z*(a.z??0));respiratoryDeviation=Math.max(respiratoryDeviation,actual.distanceTo(new Vector3(...point(asset,c,t,id))));}
 for(const side of ["l","r"]){const toe=point(asset,c,t,"contact-"+side),heel=point(asset,c,t,"heel-"+side),mid=toe.map((v,j)=>(v+heel[j])/2-f.o[j]),dot=v=>v.reduce((sum,n,j)=>sum+n*mid[j],0),x=dot(f.u),y=dot(f.v);for(const u of [.25,.75]){const sample=toe.map((v,j)=>v*u+heel[j]*(1-u)-f.o[j]),local=[f.u,f.v,f.w].map(v=>v.reduce((sum,n,j)=>sum+n*sample[j],0)),surface=grip(local[0],local[2]);if(!Number.isFinite(surface))throw Error("Shoe left the deck at "+t);footGap=Math.max(footGap,Math.abs(local[1]-surface));}if(side==="l"){if(i===0)initial=x;frontSlide=Math.max(frontSlide,x-initial);}}
 pitch=Math.max(pitch,Math.atan2(f.u[1],f.u[0])*180/Math.PI);
 if(t>=a&&t<=b){const u=(t-a)/(b-a),p=centres(t),line=first.clone().lerp(last,u);arc=Math.max(arc,Math.abs(p.y-line.y-4.905*(t-a)*(b-t)));side=Math.max(side,Math.hypot(p.x-line.x,p.z-line.z));}}
console.log({active,burial,arc,side,pitch,footGap,frontSlide,respiratoryDeviation,flight:b-a});
if(c.durationS!==1.7||Math.abs(b-a-.35)>.001||active>.003||burial>.002||arc>.003||side>.004||pitch<35||pitch>42||respiratoryDeviation>1e-8||footGap>.002||frontSlide<.065)process.exitCode=1;
