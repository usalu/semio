/** 🛞 Ground support and physical wheel clearance from independent Three.js transforms. */
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {Matrix4,Vector3,Quaternion} from "three";
import {solveChain} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import {sampleClip} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
const rad=Math.PI/180;
function matrix(p){return new Matrix4().makeRotationZ((p.angleDeg??0)*rad).multiply(new Matrix4().makeRotationY(-(p.abductionDeg??0)*rad)).multiply(new Matrix4().makeRotationX(-(p.twistDeg??0)*rad));}
function independent(bones,q){
 const base=new Matrix4().makeTranslation(q.root.x,q.root.y,0).multiply(matrix(q.root)),frames={};
 for(const b of bones){const o=q.offsets[b.id]??{},j=b.joint,a=(j.axisDeg??0)*rad,s=j.type==="prismatic"?(o.dx??0)*Math.cos(a)+(o.dy??0)*Math.sin(a):0;
 frames[b.id]=(frames[b.parent]??base).clone().multiply(new Matrix4().makeTranslation(b.x+s*Math.cos(a),b.y+s*Math.sin(a),b.z??0)).multiply(matrix(b));
 if(j.type==="revolute")frames[b.id].multiply(matrix(o));}
 return frames;
}
const dir=resolve("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🚜️vehicles");
for(const [id,cid] of [["city-bus","arrive-kneel-doors"],["city-bicycle","brake-and-park"],["motor-scooter","stop-and-shut-down"]]){
 const asset=JSON.parse(readFileSync(resolve(dir,id,"🔣️.json"),"utf8")).asset,c=asset.clips.find(c=>c.id===cid),all=asset.anchors.filter(a=>a.kind==="contact");
 let rollError=0,rollTime=0;const prior={};let height=0,drift=0,penetration=0,difference=0,frontTyre=0,rearTyre=0,parkedRear=0,kneel=0;const planted={};
 const times=[...new Set([...Array.from({length:501},(_,i)=>c.durationS*i/500),...c.contacts.flatMap(s=>[s.fromS,s.toS]),...c.keys.map(k=>k.t)])].sort((a,b)=>a-b);
 for(const t of times){const q=sampleClip(asset,c,t),native=solveChain(asset.rig,q.offsets,q.root),m=independent(asset.rig.bones,q);
 for(const a of all){const p=new Vector3(a.x,a.y,a.z??0).applyMatrix4(m[a.bone]),f=native[a.bone].frame;difference=Math.max(difference,...[0,1,2].map((j)=>Math.abs(p.toArray()[j]-(f.o[j]+f.u[j]*a.x+f.v[j]*a.y+f.w[j]*(a.z??0)))));
 penetration=Math.max(penetration,-p.y);if(!q.contacts.includes(a.id))continue;height=Math.max(height,Math.abs(p.y));if(a.id.startsWith("stand-")){planted[a.id]??=p;drift=Math.max(drift,p.distanceTo(planted[a.id]));}}
 for(const side of ["f","r"]){const wid="wheel-"+side,b=asset.rig.bones.find(b=>b.id===wid),origin=new Vector3().setFromMatrixPosition(m[wid]),rim=new Vector3(0,0,1).transformDirection(m[wid]),radius=b.lengthM,clearance=origin.y-radius*Math.sqrt(1-rim.y*rim.y);
 const spin=new Quaternion().setFromRotationMatrix(m[wid]),prev=prior[wid],active=q.contacts.some(a=>a==="contact-"+side||a.startsWith("contact-"+side+"-"));
 if(prev&&active&&prev.active){const delta=spin.clone().multiply(prev.spin.clone().invert());if(delta.w<0)delta.set(-delta.x,-delta.y,-delta.z,-delta.w);const axis=new Vector3(delta.x,delta.y,delta.z),angle=2*Math.atan2(axis.length(),delta.w);const turn=angle*axis.normalize().dot(rim);
 const forward=new Vector3().crossVectors(new Vector3(0,1,0),rim).normalize(),distance=origin.clone().sub(prev.origin).dot(forward);
 const err=Math.abs(distance+turn*radius);if(err>rollError){rollError=err;rollTime=t;}}
 prior[wid]={spin,origin,active};
 if(side==="f")frontTyre=Math.max(frontTyre,Math.abs(clearance));else if(q.contacts.some(id=>id.startsWith("contact-r")))rearTyre=Math.max(rearTyre,Math.abs(clearance));else parkedRear=clearance;}
 if(id==="city-bus"&&t===7)kneel=q.root.angleDeg;
 }
 console.log(id,{rollError,rollTime,height,drift,penetration,difference,frontTyre,rearTyre,parkedRear,kneel});
 if(rollError>.0003||height>.0015||drift>.002||penetration>.0015||difference>1e-8||frontTyre>.003||rearTyre>.002||id==="city-bus"&&kneel>-.5||id!=="city-bus"&&parkedRear<.02)process.exitCode=1;
}
