import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {Matrix4,Vector3} from "three";
import {solveChain} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import {sampleClip} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
function point(asset,clip,t,id){
 const q=sampleClip(asset,clip,t),a=asset.anchors.find(x=>x.id===id),{o,u,v,w}=solveChain(asset.rig,q.offsets,q.root)[a.bone].frame;
 const m=new Matrix4().set(...[0,1,2].flatMap(i=>[u[i],v[i],w[i],o[i]]),0,0,0,1);return new Vector3(a.x,a.y,a.z??0).applyMatrix4(m).toArray();
}
const asset=JSON.parse(readFileSync(resolve("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/person-sweeping/🔣️.json"),"utf8")).asset;
const c=asset.clips.find(x=>x.id==="sweep-stroke");
for(const t of [0,.4,.6,.8,1,1.2,1.4]) console.log(t,Object.fromEntries(["broom-tip","grip-r","grip-l","heel-r","ball-r"].map(a=>[a,point(asset,c,t,a)])));
