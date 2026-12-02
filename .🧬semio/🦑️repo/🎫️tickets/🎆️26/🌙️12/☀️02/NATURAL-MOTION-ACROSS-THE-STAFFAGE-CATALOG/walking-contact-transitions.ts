import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {Matrix4,Vector3} from "three";
import {solveChain} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import {sampleClip} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
for(const [id,clipId] of [["pregnant-person","waddle-walk"],["person-pushing-bicycle","push-walk"],["parent-with-stroller","push-walk"]]){
 const asset=JSON.parse(readFileSync(resolve("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/"+id+"/🔣️.json"),"utf8")).asset;
 const clip=asset.clips.find(c=>c.id===clipId);
 let worst=0,seam=0,when=0;
 for(const t of new Set(clip.contacts.flatMap(span=>[span.fromS,span.toS]))){
 const before=sampleClip(asset,clip,t-1e-7),after=sampleClip(asset,clip,t+1e-7);
 const delta=new Vector3(after.root.x-before.root.x,after.root.y-before.root.y,0);
 if(delta.length()>worst){worst=delta.length();when=t;}
 if(t===clip.durationS)seam=delta.length();
 if(delta.length()>.002 && (id!=="person-pushing-bicycle" || t<.95))console.log(id,t,delta.toArray(),before.contacts,after.contacts);
 }
 console.log(id,{worst,seam,when});
 if(worst>.0005)process.exitCode=1;
}
