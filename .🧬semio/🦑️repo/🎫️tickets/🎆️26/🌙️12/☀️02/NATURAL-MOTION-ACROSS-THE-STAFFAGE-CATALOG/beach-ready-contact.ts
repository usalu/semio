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
function measure(){
 let worst=0, height=-Infinity, low=Infinity;
 for (let frame=0;frame<=72;frame++){
 const sample=sampleClip(asset,clip,frame/60), first=sampleClip(asset,clip,0);
 for(const side of ["l","r"]){
 const xyz=foot(sample.offsets,sample.root,side),xyz0=foot(first.offsets,first.root,side);
 for(const i of [0,3])worst=Math.max(worst,Math.hypot(...xyz.slice(i,i+3).map((v,j)=>v-xyz0[i+j])));
 }
 const y=sample.offsets["hip-lift"].dy; height=Math.max(height,y);low=Math.min(low,y);
 }
 console.log(JSON.stringify({footDisplacementM:worst,hipTravelM:height-low}));
 if(worst>.001 || height-low<.024)throw Error("ready stance requires planted feet throughout a 25 mm bob");
}
measure();
