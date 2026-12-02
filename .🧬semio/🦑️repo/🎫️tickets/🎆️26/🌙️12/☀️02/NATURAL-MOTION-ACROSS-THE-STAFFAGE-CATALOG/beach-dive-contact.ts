import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {Matrix4,Vector3} from "three";
import {solveChain} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import {sampleClip} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
const file=resolve("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/beach-volleyball-player/🔣️.json");
const asset=JSON.parse(readFileSync(file,"utf8")).asset;
function landmarks(asset,q){
 const f=solveChain(asset.rig,q.offsets,q.root),result={};
 for(const a of asset.anchors.filter(a=>a.kind==="contact" && a.id!=="pancake-palm-r")){
 const {o,u,v,w}=f[a.bone].frame;
 result[a.id]=[0,1,2].map(i=>o[i]+u[i]*a.x+v[i]*a.y+w[i]*(a.z??0));
 }
 return result;
}
for(const id of ["sprawl","sand-dive"]){
 const c=asset.clips.find(c=>c.id===id);let buried=0,support=0;
 for(let i=0;i<=300;i++){const t=c.durationS*i/300,q=sampleClip(asset,c,t),points=landmarks(asset,q);
 for(const [a,xyz] of Object.entries(points)){
 buried=Math.max(buried,-xyz[1]);
 if(q.contacts.includes(a))support=Math.max(support,Math.abs(xyz[1]));
 }}
 console.log(id,{buried,support});if(buried>.012||support>.022)process.exitCode=1;
}
