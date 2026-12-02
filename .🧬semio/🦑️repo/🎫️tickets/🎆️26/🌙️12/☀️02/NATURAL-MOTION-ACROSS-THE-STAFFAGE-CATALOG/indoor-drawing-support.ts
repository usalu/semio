import {readFileSync,writeFileSync} from "node:fs";
import {resolve} from "node:path";
import {Matrix4,Vector3} from "three";
import {solveChain} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import {sampleClip} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
import { evaluateDrawing } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
const path=resolve("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/volleyball-player/🔣️.json"),{asset}=JSON.parse(readFileSync(path,"utf8"));const speeds={walk:[1.4,0],backpedal:[-2,0],jog:[3,0],run:[5.5,0],"shuffle-left":[0,1.5],"shuffle-right":[0,-1.5],"crossover-left":[0,2.6],"crossover-right":[0,-2.6],"swing-block-close":[0,2.6]};
const results={};
function center(c,t){const q=sampleClip(asset,c,t),f=solveChain(asset.rig,q.offsets,q.root),v=new Vector3();let mass=0;for(const b of asset.rig.bones){const m=b.mass;if(!m)continue;const {o,u,v:axis,w}=f[b.id].frame;v.addScaledVector(new Vector3(...[0,1,2].map(j=>o[j]+u[j]*m.comX+axis[j]*m.comY+w[j]*(m.comZ??0))),m.kg);mass+=m.kg;}return v.divideScalar(mass);}

for(const c of asset.clips){const [vx,vz]=speeds[c.id]??[0,0];let height=0,drift=0,delta=0,arc=0,horizontal=0;const details={};
 for(const span of c.contacts){const a=asset.anchors.find(a=>a.id===span.anchor);let start;let dy=0,dx=0;for(let i=0;i<=30;i++){const t=span.fromS+1e-8+(span.toS-span.fromS-2e-8)*i/30,d=evaluateDrawing(asset,{kind:"clip",clip:c.id,timeS:t}),{o,u,v,w}=d.bones[a.bone].frame,p=new Vector3(o.x+u.x*a.x+v.x*a.y+w.x*(a.z??0),o.y+u.y*a.x+v.y*a.y+w.y*(a.z??0),o.z+u.z*a.x+v.z*a.y+w.z*(a.z??0));
 const q=sampleClip(asset,c,t),f=solveChain(asset.rig,q.offsets,q.root)[a.bone].frame;const raw=new Vector3(...[0,1,2].map(j=>f.o[j]+f.u[j]*a.x+f.v[j]*a.y+f.w[j]*(a.z??0)));delta=Math.max(delta,p.distanceTo(raw));height=Math.max(height,Math.abs(p.y));dy=Math.max(dy,Math.abs(p.y));if(!start)start=p.clone();if(/^(contact|heel)-[lr]$/.test(a.id)){const slip=Math.hypot(p.x+vx*(t-span.fromS)-start.x,p.z+vz*(t-span.fromS)-start.z);drift=Math.max(drift,slip);dx=Math.max(dx,slip);}}details[a.id+"@"+span.fromS]=[dy,dx];}
 for(const p of c.phases.filter(p=>p.ballistic)){const a=p.fromS,b=p.toS,left=center(c,a),right=center(c,b);for(let i=0;i<=60;i++){const u=i/60,t=a+(b-a)*u,q=center(c,t),ref=left.clone().lerp(right,u);arc=Math.max(arc,Math.abs(q.y-ref.y-4.905*(t-a)*(b-t)));horizontal=Math.max(horizontal,Math.hypot(q.x-ref.x,q.z-ref.z));}}
 if(delta>1e-8||height>.004||drift>.005||asset.clips.indexOf(c)>=9&&(arc>.005||horizontal>.005))process.exitCode=1;results[c.id]={height,drift,delta,arc,horizontal,details};console.log(c.id,(1000*height).toFixed(2),(1000*drift).toFixed(2),(1000*delta).toFixed(2));}
writeFileSync(resolve(import.meta.dir,"🗑️generated",process.argv[2]??"indoor-drawing-support.json"),JSON.stringify(results));