/** 🧳 Compare the unwrapped world wheel rotation with axle travel across two loop seams. */
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {Matrix4,Vector3} from "three";
import {evaluateDrawing} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
const dir=resolve("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/traveller-with-rolling-suitcase"),{asset}=JSON.parse(readFileSync(resolve(dir,"🔣️.json"),"utf8"));
const c=asset.clips.find(c=>c.id==="pull-walk"),r=asset.rig.bones.find(b=>b.id==="case-wheels").lengthM;
function wheel(t){const d=evaluateDrawing(asset,{kind:"clip",clip:c.id,timeS:t}),{o,u,v,w}=d.bones["case-wheels"].frame,basis=new Matrix4().makeBasis(new Vector3(u.x,u.y,u.z),new Vector3(v.x,v.y,v.z),new Vector3(w.x,w.y,w.z)),axis=new Vector3(1,0,0).applyMatrix4(basis);return {angle:Math.atan2(axis.y,axis.x),x:o.x,y:o.y};}
const start=wheel(0);let last=start,angle=0,total=0,local=0,floor=0,seam=0;
for(let i=1;i<=960;i++){const t=2*c.durationS*i/960,n=wheel(t),da=Math.atan2(Math.sin(n.angle-last.angle),Math.cos(n.angle-last.angle)),dx=n.x-last.x;angle+=da;local=Math.max(local,Math.abs(dx+r*da));total=Math.max(total,Math.abs(n.x-start.x+r*angle));floor=Math.max(floor,Math.abs(n.y-r));last=n;}
for(const t of [c.durationS,2*c.durationS]){const e=.0001,l=wheel(t-e),m=wheel(t),r=wheel(t+e),diff=(x,y)=>Math.atan2(Math.sin(x-y),Math.cos(x-y));seam=Math.max(seam,Math.abs(diff(r.angle,m.angle)-diff(m.angle,l.angle))/e);}
console.log({advance:c.advanceM,radius:r,turns:angle/(2*Math.PI),total,local,floor,seam});if(Math.abs(angle/(2*Math.PI)+10)>.0005||total>.0003||local>.00015||seam>.5)process.exitCode=1;
