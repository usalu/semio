import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {Matrix4,Vector3} from "three";
import {solveChain} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import {sampleClip} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
function point(asset,clip,t,id){
 const q=sampleClip(asset,clip,t),a=asset.anchors.find(x=>x.id===id),{o,u,v,w}=solveChain(asset.rig,q.offsets,q.root)[a.bone].frame;
 return [0,1,2].map(i=>o[i]+u[i]*a.x+v[i]*a.y+w[i]*(a.z??0));
}
for(const [id,cid] of [["person-stretching","stretch-routine"],["jogger","stretch"]]){
 const asset=JSON.parse(readFileSync(resolve("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/"+id+"/🔣️.json"),"utf8")).asset;
 const c=asset.clips.find(c=>c.id===cid);let drift=0,height=0,buried=0,detail;
 for(const span of c.contacts){
 const from=point(asset,c,span.fromS+1e-6,span.anchor);
 for(let i=0;i<=100;i++){const t=span.fromS+1e-6+(span.toS-span.fromS-2e-6)*i/100,p=point(asset,c,t,span.anchor);
 const d=Math.hypot(p[0]-from[0],p[2]-from[2]);drift=Math.max(drift,d);height=Math.max(height,Math.abs(p[1]));}}
 for(let i=0;i<=150;i++){const t=c.durationS*i/150;for(const a of asset.anchors.filter(a=>a.kind==="contact"))buried=Math.max(buried,-point(asset,c,t,a.id)[1]);}
 console.log(id,{drift,height,buried});if(drift>.015||height>.01||buried>.01)process.exitCode=1;
}
