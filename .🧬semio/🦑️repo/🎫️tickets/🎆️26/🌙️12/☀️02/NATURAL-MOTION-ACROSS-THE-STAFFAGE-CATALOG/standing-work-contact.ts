import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {Matrix4,Vector3} from "three";
import {solveChain} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import {sampleClip} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
function point(asset,clip,t,id){
 const q=sampleClip(asset,clip,t),a=asset.anchors.find(x=>x.id===id),{o,u,v,w}=solveChain(asset.rig,q.offsets,q.root)[a.bone].frame;
 const m=new Matrix4().set(...[0,1,2].flatMap(i=>[u[i],v[i],w[i],o[i]]),0,0,0,1);return new Vector3(a.x,a.y,a.z??0).applyMatrix4(m).toArray();
}
const cases=[["worker-carrying-box","squat-lift"],["photographer-with-camera","crouch-and-shoot"],["construction-worker-with-shovel","dig-cycle"],["dancer","plies-and-rises"],["person-hanging-laundry","hang-shirt"]];
for(const [id,cid] of cases){
 const asset=JSON.parse(readFileSync(resolve("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/"+id+"/🔣️.json"),"utf8")).asset;
 const c=asset.clips.find(c=>c.id===cid);const results={};
 for(const span of c.contacts){
 const a=span.anchor,first=point(asset,c,span.fromS+1e-6,a);let drift=0,height=0,low=1;
 for(let i=0;i<=120;i++){const t=span.fromS+1e-6+(span.toS-span.fromS-2e-6)*i/120,p=point(asset,c,t,a);
 drift=Math.max(drift,Math.hypot(p[0]-first[0],p[2]-first[2]));height=Math.max(height,Math.abs(p[1]));low=Math.min(low,p[1]);}
 if(a==="blade-tip"&&height>.006||a==="basket-base"&&(height>.006||drift>.008)||a==="box-base"&&(height>.006||drift>.008))process.exitCode=1;
 results[a]=[drift,height,low].map(v=>+v.toFixed(5));
 if((a.startsWith("contact-")||a.startsWith("heel-"))&&(drift>.008||height>.006))process.exitCode=1;
 }
 const pt=(t,a)=>point(asset,c,t,a),y=(t,a)=>pt(t,a)[1],root=t=>sampleClip(asset,c,t).root.y;
 const criteria={
 "worker-carrying-box":()=>y(2.6,"box-base")>.55&&Math.abs(y(.7,"box-base"))<.002,
 "photographer-with-camera":()=>root(0)-root(2)>.35&&Math.hypot(...pt(2,"grip-r").map((v,i)=>v-pt(2,"nostrils")[i]))<.18,
 "construction-worker-with-shovel":()=>y(2.6,"blade-tip")>.8&&y(2.9,"blade-tip")>.8&&pt(2.9,"blade-tip")[2]<-.12,
 "dancer":()=>root(0)-root(1)>.09&&y(3,"heel-r")>.09&&y(3,"grip-r")>y(3,"nostrils"),
 "person-hanging-laundry":()=>y(3.8,"grip-r")-y(0,"grip-r")>.85&&y(5.6,"grip-r")>y(5.6,"nostrils"),
 };
 if(!criteria[id]()) throw Error(id+" action cue failed");
 console.log(id,results);
}
