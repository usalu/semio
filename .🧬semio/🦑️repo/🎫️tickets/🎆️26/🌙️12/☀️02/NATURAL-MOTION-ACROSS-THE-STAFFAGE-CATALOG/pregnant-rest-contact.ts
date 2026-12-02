/** 🤰 Read all four foot supports through two full breathing and back-stretch cycles. */
import{readFileSync}from"node:fs";import{evaluateDrawing}from"../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
const{asset}=JSON.parse(readFileSync("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/pregnant-person/🔣️.json","utf8")),c=asset.clips.find(c=>c.id==="rest-and-breathe"),ref={};let slip=0,height=0,back=0;
for(let i=0;i<=600;i++){const d=evaluateDrawing(asset,{kind:"clip",clip:c.id,timeS:2*c.durationS*i/600});for(const s of c.contacts){const p=d.anchors[s.anchor];ref[s.anchor]??=p;const q=ref[s.anchor];slip=Math.max(slip,Math.hypot(p.at.x-q.at.x,p.z-q.z));height=Math.max(height,Math.abs(p.at.y));}
 const f=d.bones.torso.frame;ref.torso??=f;back=Math.max(back,Math.abs(f.u.x-ref.torso.u.x));}
console.log({slip,height,back});if(slip>.001||height>.001||back<.03)process.exitCode=1;