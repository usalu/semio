import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {Matrix4,Vector3} from "three";
import {solveChain} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import {sampleClip} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
const file=resolve("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/beach-volleyball-player/🔣️.json");
const asset=JSON.parse(readFileSync(file,"utf8")).asset;
const clip=asset.clips.find(c=>c.id==="ready-stance");
function foot(offsets,root,side){
 const {o,u,v,w}=solveChain(asset.rig,offsets,root)["foot-"+side].frame;
 const m=new Matrix4().set(...[0,1,2].flatMap(i=>[u[i],v[i],w[i],o[i]]),0,0,0,1);
 return ["heel-","contact-"].flatMap(prefix=>{const a=asset.anchors.find(a=>a.id===prefix+side);return new Vector3(a.x,a.y,a.z??0).applyMatrix4(m).toArray()});
}
for (const id of ["crossover-left","crossover-right"]) {
 const c=asset.clips.find(c=>c.id===id);
 let maxStanceError=0,minClearance=1;
 for(let i=0;i<88;i++){
 const phase=i%44/44,side=(i<44)===(id==="crossover-left")?"l":"r";
 const q=sampleClip(asset,c,i*.005),opposite=side==="l"?"r":"l";
 for(const j of [1,4]) {
 maxStanceError=Math.max(maxStanceError,Math.abs(foot(q.offsets,q.root,side)[j]));
 if(phase>=.4&&phase<=.6)minClearance=Math.min(minClearance,foot(q.offsets,q.root,opposite)[j]);
 }
 }
 console.log(id,{maxStanceError,minClearance});
 if(maxStanceError>.003 || minClearance<.05)throw Error("Crossing step must clear sand while its support foot bears weight");
}
