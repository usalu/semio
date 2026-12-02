/** 🧳 Check the traveller's hand and the rolling/standing contact transfer throughout the tilt. */
import{readFileSync}from"node:fs";import{evaluateDrawing}from"../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
const {asset}=JSON.parse(readFileSync("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/traveller-with-rolling-suitcase/🔣️.json","utf8")),clip=asset.clips.find(c=>c.id==="tilt-and-go"),r=asset.rig.bones.find(b=>b.id==="case-wheels").lengthM;
let start,previous,angle=0,plant=0,road=0,rolling=0,hand=0,bed=0;for(let i=0;i<=600;i++){
 const t=clip.durationS*i/600,d=evaluateDrawing(asset,{kind:"clip",clip:clip.id,timeS:t}),point=id=>{const p=d.anchors[id];return[p.at.x,p.at.y,p.z];},wheel=d.bones["case-wheels"].frame,foot=point("case-foot-l"),grip=point("grip-l"),handle=point("case-handle"),a=Math.atan2(wheel.u.y,wheel.u.x);
 start??={foot,x:wheel.o.x,a};previous??=a;angle+=Math.atan2(Math.sin(a-previous),Math.cos(a-previous));previous=a;
 if(t<=clip.contacts.find(s=>s.anchor==="case-foot-l").toS)plant=Math.max(plant,Math.hypot(...foot.map((v,j)=>v-start.foot[j])));
 road=Math.max(road,Math.abs(wheel.o.y-r));rolling=Math.max(rolling,Math.abs(wheel.o.x-start.x+r*angle));hand=Math.max(hand,Math.hypot(...grip.map((v,j)=>v-handle[j])));bed=Math.max(bed,-foot[1]);
}
console.log({plant,road,rolling,hand,bed,turns:angle/(2*Math.PI)});if(plant>.002||road>.002||rolling>.001||hand>.004||bed>.001)process.exitCode=1;