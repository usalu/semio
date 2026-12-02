import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {Matrix4,Vector3} from "three";
import {solveChain} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import {sampleClip} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
const file=resolve("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/beach-volleyball-player/🔣️.json");
const asset=JSON.parse(readFileSync(file,"utf8")).asset;
const ids=["block-jump","swing-block-jump","jump-serve","jump-float-serve"];
function point(asset,clip,t,id){
 const q=sampleClip(asset,clip,t),a=asset.anchors.find(x=>x.id===id),{o,u,v,w}=solveChain(asset.rig,q.offsets,q.root)[a.bone].frame;
 return [0,1,2].map(i=>o[i]+u[i]*a.x+v[i]*a.y+w[i]*(a.z??0));
}

for(const id of ids){const c=asset.clips.find(c=>c.id===id);let drift=0,height=0,burial=0,arc=0,horizontal=0;const centres=t=>{const q=sampleClip(asset,c,t),frames=solveChain(asset.rig,q.offsets,q.root),sum=new Vector3();let mass=0;for(const b of asset.rig.bones){if(!b.mass)continue;const {o,u,v,w}=frames[b.id].frame,m=new Matrix4().set(...[0,1,2].flatMap(i=>[u[i],v[i],w[i],o[i]]),0,0,0,1);sum.addScaledVector(new Vector3(b.mass.comX,b.mass.comY,b.mass.comZ??0).applyMatrix4(m),b.mass.kg);mass+=b.mass.kg;}return sum.divideScalar(mass);};
 for(const span of c.contacts.filter(s=>/^(heel|contact)-[lr]$/.test(s.anchor))){const start=point(asset,c,span.fromS+1e-8,span.anchor);
 for(let i=0;i<=80;i++){const t=span.fromS+(span.toS-span.fromS)*i/80,p=point(asset,c,t,span.anchor);height=Math.max(height,Math.abs(p[1]));drift=Math.max(drift,Math.hypot(p[0]-start[0],p[2]-start[2]));}}
 const flight=c.phases.find(p=>p.id==="flight"),a=flight.fromS,b=flight.toS,first=centres(a),last=centres(b);
 for(let i=0;i<=150;i++){const u=i/150,t=a+(b-a)*u,q=centres(t),line=first.clone().lerp(last,u);arc=Math.max(arc,Math.abs(q.y-line.y-4.905*(t-a)*(b-t)));horizontal=Math.max(horizontal,Math.hypot(q.x-line.x,q.z-line.z));}
 for(let i=0;i<=240;i++)for(const a of ["heel-l","contact-l","heel-r","contact-r"])burial=Math.max(burial,-point(asset,c,c.durationS*i/240,a)[1]);
 console.log(id,{drift,height,burial,arc,horizontal});if(drift>.008||height>.006||burial>.006||arc>.005||horizontal>.012)process.exitCode=1;
}
