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

const ids=["overhand-set","back-set","bump-set","forearm-pass","dig","hand-signal","celebrate"];
for(const id of ids){const c=asset.clips.find(c=>c.id===id);let drift=0,height=0,burial=0,slide=0,ball=0;
 for(const span of c.contacts){const start=point(asset,c,span.fromS+1e-8,span.anchor);for(let i=0;i<=100;i++){const p=point(asset,c,span.fromS+(span.toS-span.fromS)*i/100,span.anchor),d=Math.hypot(p[0]-start[0],p[2]-start[2]);if(span.anchor==="pancake-palm-r")slide=Math.max(slide,d);else drift=Math.max(drift,d);height=Math.max(height,Math.abs(p[1]));}}
 for(let i=0;i<=240;i++)for(const a of ["heel-l","contact-l","heel-r","contact-r",...(id==="pancake"?["pancake-palm-r"]:[])])burial=Math.max(burial,-point(asset,c,c.durationS*i/240,a)[1]);
 if(id==="pancake")ball=point(asset,c,.9,"ball-dorsum-r")[1];console.log(id,{drift,height,burial,slide,ball});if(drift>.008||height>.006||burial>.006||id==="pancake"&&(slide<.035||ball<.132||ball>.145))process.exitCode=1;}