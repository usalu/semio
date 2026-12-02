/** 🛞 Measures distance travelled against wheel rotation in the native rig. */
import { readdirSync,readFileSync } from "node:fs";
import {resolve,join} from "node:path";
import {pathToFileURL} from "node:url";
const staffage=resolve(import.meta.dir,"../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const {evaluateDrawing}=await import(pathToFileURL(join(staffage,"🔨️modules/🧮️evaluation/🟦️.ts")).href);
const dir=join(staffage,"🗂️catalog/🚜️vehicles");
for(const slug of readdirSync(dir).filter(id=>/^[a-z]/.test(id)).sort()){
 const {asset}=JSON.parse(readFileSync(join(dir,slug,"🔣️.json"),"utf8"));
 for(const clip of asset.clips){
  const wheels=asset.rig.bones.filter(b=>/^(?:wheel-|ws-)/.test(b.id) && b.joint?.type==="revolute");
  if(!wheels.length)continue;
  const sample=(t)=>evaluateDrawing(asset,{kind:"clip",clip:clip.id,timeS:t});
  const end=sample(clip.durationS-1e-6),start=sample(0);
  const x=end.root.x-start.root.x;
  if(Math.abs(x)<.1)continue;
  const contactsByWheel = new Map(wheels.map(wheel => [wheel.id, asset.anchors.filter(anchor => anchor.bone === wheel.parent || anchor.bone === wheel.id).map(anchor => anchor.id)]));
  let max=0, supported=0;
  let supportedWheel="";
  let previous=start;
  for(let i=1;i<=200;i++){
   const now=sample(Math.min(clip.durationS*i/200,clip.durationS-1e-6));
   for(const b of wheels){
    const from=previous.bones[b.id],to=now.bones[b.id];
    const distance=Math.hypot(to.frame.o.x-from.frame.o.x,to.frame.o.z-from.frame.o.z);
    const roll=Math.abs(to.offset.angleDeg-from.offset.angleDeg)*b.lengthM*Math.PI/180;
    const error = Math.abs(distance-roll);
    max=Math.max(max,error);
    if (error > supported && contactsByWheel.get(b.id).some(id => previous.contacts.includes(id) && now.contacts.includes(id))) {
     supported = error;
     supportedWheel = b.id;
    }
   }
   previous=now;
  }
  console.log(slug,clip.id,x.toFixed(3),wheels.map(b=>[(Math.abs(end.bones[b.id].offset.angleDeg-start.bones[b.id].offset.angleDeg)*b.lengthM*Math.PI/180).toFixed(3)]).join("/"),max.toFixed(4),supported.toFixed(4),supportedWheel);
 }
}
