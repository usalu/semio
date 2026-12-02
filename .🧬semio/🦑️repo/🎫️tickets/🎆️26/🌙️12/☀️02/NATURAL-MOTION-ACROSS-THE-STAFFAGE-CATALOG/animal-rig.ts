/** 🐾 Fit the authored limb keys to load-bearing contacts and measure the resulting native motion. */
import {readFileSync,writeFileSync,readdirSync} from "node:fs";
import {join} from "node:path";
import {Matrix4,Vector3} from "three";
import {sampleClip} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
import {solveChain} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
export const dir="🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🐕️animals", out=join(import.meta.dir,"🗑️generated");
export const clamp=(v,l,h)=>Math.max(l,Math.min(v,h));
export function position(frame,anchor){
 const {o,u,v,w}=frame;
 const m=new Matrix4().set(...[0,1,2].flatMap(i=>[u[i],v[i],w[i],o[i]]),0,0,0,1);
 return new Vector3(anchor.x,anchor.y,anchor.z??0).applyMatrix4(m);
}
export function native(asset,clip,time){
 const s=sampleClip(asset,clip,time), frames=solveChain(asset.rig,s.offsets,s.root);
 return {s,point:a=>position(frames[a.bone].frame,a)};
}
export function limb(a,bones){
 const ids=[];
 for(let id=a.bone;id&&/-(?:[fh]?[nf])$/.test(id);id=bones[id].parent)
  if(bones[id].joint?.type==="revolute"&&!/^(ilium|hip|coat)-/.test(id))ids.push(id);
 return ids;
}
export function measure(asset,clip){
 let worst=0,height=0,sum=0,count=0;
 for(const span of clip.contacts){
  const a=asset.anchors.find(x=>x.id===span.anchor);
  if(!/^(contact|foot|ground|bark)-/.test(a.id))continue;
  const steps=Math.max(2,Math.ceil((span.toS-span.fromS)*clip.fps));
  const start=native(asset,clip,span.fromS).point(a);
  for(let n=0;n<=steps;n++){
   const p=native(asset,clip,Math.min(span.toS-1e-8,span.fromS+(span.toS-span.fromS)*n/steps)).point(a);
   const slip=Math.hypot(p.x-start.x,p.z-start.z);
   worst=Math.max(worst,slip);sum+=slip*slip;count++;
   if(!a.id.startsWith("bark-"))height=Math.max(height,Math.abs(p.y));
  }
 }
 return {worst,rms:Math.sqrt(sum/(count||1)),height};
}
export {readFileSync,writeFileSync,readdirSync,join,sampleClip,solveChain,Vector3,Matrix4};
