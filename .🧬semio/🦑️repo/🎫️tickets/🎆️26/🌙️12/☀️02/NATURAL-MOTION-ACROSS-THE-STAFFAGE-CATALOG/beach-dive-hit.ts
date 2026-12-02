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
const reference={"sprawl":[1.5753648115,.2938607203,-.0024197834],"sand-dive":[2.4073591336,.3599401607,-.0712196734]};
for(const c of asset.clips.filter(c=>reference[c.id])){const e=c.events.find(e=>e.title.en.includes("Ball contact")),a=asset.anchors.find(a=>a.id===e.target),q=sampleClip(asset,c,e.t),f=solveChain(asset.rig,q.offsets,q.root)[a.bone].frame,p=[0,1,2].map(j=>f.o[j]+f.u[j]*a.x+f.v[j]*a.y+f.w[j]*(a.z??0)),error=Math.hypot(...p.map((v,j)=>v-reference[c.id][j]));console.log(c.id,"platform",error);if(error>.002)process.exitCode=1;}

const c=asset.clips.find(c=>c.id==="sand-dive"),a=.4,b=.68;function centre(t){const q=sampleClip(asset,c,t),f=solveChain(asset.rig,q.offsets,q.root),p=[0,0,0];let m=0;for(const z of asset.rig.bones){if(!z.mass)continue;const v=z.mass,F=f[z.id].frame;for(let j=0;j<3;j++)p[j]+=v.kg*(F.o[j]+F.u[j]*v.comX+F.v[j]*v.comY+F.w[j]*(v.comZ??0));m+=v.kg;}return p.map(x=>x/m);}
const first=centre(a),last=centre(b);let err=[0,0,0];for(let i=0;i<=100;i++){const u=i/100,t=a+(b-a)*u,q=centre(t);for(let j=0;j<3;j++)err[j]=Math.max(err[j],Math.abs(q[j]-((1-u)*first[j]+u*last[j]+(j===1?4.905*(t-a)*(b-t):0))));}console.log("sand-dive flight",err);if(Math.max(...err)>.006)process.exitCode=1;
