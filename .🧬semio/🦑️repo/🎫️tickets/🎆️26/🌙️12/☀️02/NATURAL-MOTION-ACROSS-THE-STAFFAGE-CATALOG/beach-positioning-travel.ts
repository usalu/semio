import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {Matrix4,Vector3} from "three";
import {solveChain} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import {sampleClip} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
const file=resolve("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/beach-volleyball-player/🔣️.json");
const asset=JSON.parse(readFileSync(file,"utf8")).asset;
function point(asset,clip,t,id){
 const q=sampleClip(asset,clip,t),a=asset.anchors.find(x=>x.id===id),{o,u,v,w}=solveChain(asset.rig,q.offsets,q.root)[a.bone].frame;
 return [0,1,2].map(i=>o[i]+u[i]*a.x+v[i]*a.y+w[i]*(a.z??0));
}
const travel={"shuffle-left":[0,1.25],"shuffle-right":[0,-1.25],"side-switch-walk":[0,0]};
for(const [id,[vx,vz]] of Object.entries(travel)){
 const c=asset.clips.find(c=>c.id===id);let drift=0,height=0,heelDepth=0;
 for(const span of c.contacts){
 const first=point(asset,c,span.fromS+1e-8,span.anchor);
 for(let i=0;i<=100;i++){const dt=(span.toS-span.fromS-2e-8)*i/100,p=point(asset,c,span.fromS+1e-8+dt,span.anchor);
 drift=Math.max(drift,Math.hypot(p[0]+vx*dt-first[0],p[2]+vz*dt-first[2]));height=Math.max(height,Math.abs(p[1]));}}
 for(const side of ["l","r"])for(let i=0;i<100;i++)heelDepth=Math.max(heelDepth,-point(asset,c,c.durationS*i/100,"heel-"+side)[1]);
 if(id==="side-switch-walk"&&Math.abs(sampleClip(asset,c,c.durationS).root.x-1.5717)>.0005)throw Error("Side-switch stride distance");
 console.log(id,{drift,height,heelDepth});if(drift>.005||height>.004||heelDepth>.006)process.exitCode=1;
}
