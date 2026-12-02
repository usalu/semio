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
for(const id of ["jog","run"]){
 const c=asset.clips.find(c=>c.id===id),stance=id==="jog"?.24:.17,speed=id==="jog"?2.4:3.2;
 let maxStanceY=0,maxTravelError=0,minFlight=1,minHeel=1;
 for(let i=0;i<240;i++){const t=i*c.durationS/240, half=c.durationS/2, local=t%half;
 const side=t<half?"l":"r",other=side==="l"?"r":"l",q=sampleClip(asset,c,t),xyz=foot(q.offsets,q.root,side),swing=foot(q.offsets,q.root,other);
 if(local<=stance){const first=sampleClip(asset,c,t<half?0:half);
 maxStanceY=Math.max(maxStanceY,Math.abs(xyz[4]));
 maxTravelError=Math.max(maxTravelError,Math.abs(xyz[3]+speed*local-foot(first.offsets,first.root,side)[3]));
 }
 const flight=(local-stance)/(half-stance);if(flight>.4&&flight<.6)minFlight=Math.min(minFlight,xyz[4],swing[4]);
 minHeel=Math.min(minHeel,xyz[1],swing[1]);
 }
 console.log(id,{maxStanceY,maxTravelError,minFlight,minHeel});
 if(maxStanceY>.005||maxTravelError>.012||minFlight<.025||minHeel<-.005)throw Error("Stance must track the sand at travel speed and flight must lift both feet");
}
