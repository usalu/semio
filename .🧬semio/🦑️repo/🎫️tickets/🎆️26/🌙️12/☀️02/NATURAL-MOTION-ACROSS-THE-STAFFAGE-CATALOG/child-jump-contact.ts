import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {Matrix4,Vector3} from "three";
import {solveChain} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import {sampleClip} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
const file=resolve("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/running-child/🔣️.json");
const asset=JSON.parse(readFileSync(file,"utf8")).asset;
const c=asset.clips.find(c=>c.id==="standing-jump");
function centre(t){
 const q=sampleClip(asset,c,t), frames=solveChain(asset.rig,q.offsets,q.root);
 const p=new Vector3(), sum=new Vector3();let mass=0;
 for(const b of asset.rig.bones){if(!b.mass)continue;const {o,u,v,w}=frames[b.id].frame;
 const m=new Matrix4().set(...[0,1,2].flatMap(i=>[u[i],v[i],w[i],o[i]]),0,0,0,1);
 p.set(b.mass.comX,b.mass.comY,b.mass.comZ??0).applyMatrix4(m);
 sum.addScaledVector(p,b.mass.kg);mass+=b.mass.kg;}
 return sum.divideScalar(mass);
}
const flight=c.phases.find(p=>p.id==="flight"),a=flight.fromS,b=flight.toS,first=centre(a-1e-6),last=centre(b+1e-6);
const jump=Math.max(centre(a+1e-6).distanceTo(first),centre(b-1e-6).distanceTo(last));let error=0;
for(let i=1;i<100;i++){const u=i/100,t=a+u*(b-a),expected=first.y*(1-u)+last.y*u+4.905*(t-a)*(b-t);error=Math.max(error,Math.abs(centre(t).y-expected));}
console.log({jump,error,first:first.toArray(),last:last.toArray(),takeoff:sampleClip(asset,c,a-1e-6).root,landing:sampleClip(asset,c,b+1e-6).root});
if(jump>.001||error>.004||Math.abs(last.x-first.x)>.005)throw Error("Standing jump must leave and rejoin the ground continuously along a free-flight mass-centre parabola");

let soleSlip=0,soleHeight=0;
for(const s of c.contacts){
 const a=asset.anchors.find(a=>a.id===s.anchor);let start;
 for(let i=0;i<=100;i++){
  const t=s.fromS+(s.toS-s.fromS)*i/100,q=sampleClip(asset,c,t),{o,u,v,w}=solveChain(asset.rig,q.offsets,q.root)[a.bone].frame;
  const p=[0,1,2].map(j=>o[j]+u[j]*a.x+v[j]*a.y+w[j]*(a.z??0));
  start??=p;soleSlip=Math.max(soleSlip,Math.hypot(p[0]-start[0],p[2]-start[2]));soleHeight=Math.max(soleHeight,Math.abs(p[1]));
 }
}
console.log({soleSlip,soleHeight});if(soleSlip>.002||soleHeight>.002)process.exitCode=1;
