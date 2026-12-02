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
for(const id of ["sprawl","sand-dive"]){const c=asset.clips.find(c=>c.id===id);let drift=0,floor=0;for(const s of c.contacts.filter(s=>/^(?:heel|contact)-[lr]$/.test(s.anchor))){const n=Math.max(2,Math.ceil((s.toS-s.fromS)*100));let start;for(let i=0;i<=n;i++){const t=s.fromS+(s.toS-s.fromS)*i/n,p=landmarks(asset,sampleClip(asset,c,t))[s.anchor];start??=p;drift=Math.max(drift,Math.hypot(p[0]-start[0],p[2]-start[2]));floor=Math.max(floor,Math.abs(p[1]));}}
const plant=side=>c.contacts.filter(s=>s.anchor==="contact-"+side).at(-1).fromS;const L=plant("l"),R=plant("r");console.log(id,{drift,floor,L,R});if(drift>.005||floor>.005||Math.abs(R-L)<.15)process.exitCode=1;}
