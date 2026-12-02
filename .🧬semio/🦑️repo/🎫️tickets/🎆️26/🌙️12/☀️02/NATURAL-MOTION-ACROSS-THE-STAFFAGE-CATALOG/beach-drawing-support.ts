import {readFileSync,writeFileSync} from "node:fs";
import {resolve} from "node:path";
import {Matrix4,Vector3} from "three";
import {solveChain} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import {sampleClip} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
import { evaluateDrawing } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
const path=resolve("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/beach-volleyball-player/🔣️.json"),{asset}=JSON.parse(readFileSync(path,"utf8"));const speeds={walk:[1.4,0],backpedal:[-1.5,0],jog:[2.4,0],run:[3.2,0],"shuffle-left":[0,1.25],"shuffle-right":[0,-1.25],"crossover-left":[0,2.4],"crossover-right":[0,-2.4],"swing-block-close":[0,2.4]};
const results={};
for(const c of asset.clips){const [vx,vz]=speeds[c.id]??[0,0];let height=0,drift=0,delta=0;
 for(const span of c.contacts){const a=asset.anchors.find(a=>a.id===span.anchor);let start;for(let i=0;i<=30;i++){const t=span.fromS+1e-8+(span.toS-span.fromS-2e-8)*i/30,d=evaluateDrawing(asset,{kind:"clip",clip:c.id,timeS:t}),{o,u,v,w}=d.bones[a.bone].frame,p=new Vector3(o.x+u.x*a.x+v.x*a.y+w.x*(a.z??0),o.y+u.y*a.x+v.y*a.y+w.y*(a.z??0),o.z+u.z*a.x+v.z*a.y+w.z*(a.z??0));
 const q=sampleClip(asset,c,t),f=solveChain(asset.rig,q.offsets,q.root)[a.bone].frame;const raw=new Vector3(...[0,1,2].map(j=>f.o[j]+f.u[j]*a.x+f.v[j]*a.y+f.w[j]*(a.z??0)));delta=Math.max(delta,p.distanceTo(raw));height=Math.max(height,Math.abs(p.y));if(!start)start=p.clone();if(/^(contact|heel)-[lr]$/.test(a.id))drift=Math.max(drift,Math.hypot(p.x+vx*(t-span.fromS)-start.x,p.z+vz*(t-span.fromS)-start.z));}}
 if(delta>1e-8)process.exitCode=1;results[c.id]={height,drift,delta};console.log(c.id,(1000*height).toFixed(2),(1000*drift).toFixed(2),(1000*delta).toFixed(2));}
writeFileSync(resolve(import.meta.dir,"🗑️generated","beach-drawing-support.json"),JSON.stringify(results));