/** 🥅 Check native ball geometry against the crossbar mesh, ground contacts, gravity and no-slip rolling. */
import {readFileSync} from "node:fs";import {Vector3} from "three";import {file,crossbar} from "./football-shot";import vectors from "./football-shot-vectors.json";
import {evaluateDrawing} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
const a=JSON.parse(readFileSync(file,"utf8")).asset,c=a.clips.find(k=>k.id==="shot-on-crossbar"),mesh=crossbar(a,c);
const at=timeS=>evaluateDrawing(a,{kind:"clip",clip:c.id,timeS}),v=p=>new Vector3(p.x,p.y,p.z),ball=t=>v(at(t).bones.ball.frame.o);
let parabola=0,horizontal=0,contact=0,penetration=0,ground=0,support=0,roll=0,glyph=0;
for(const [start,end] of vectors.freeFlightS){const first=ball(start),last=ball(end);for(let n=0;n<=90;n++){const u=n/90,t=start+(end-start)*u,expected=first.clone().lerp(last,u);expected.y+=.5*vectors.gravityMS2*(t-start)*(end-t);const actual=ball(t);parabola=Math.max(parabola,Math.abs(actual.y-expected.y));horizontal=Math.max(horizontal,Math.hypot(actual.x-expected.x,actual.z-expected.z));}}
const refs=at(0),toPoint=q=>new Vector3(q.at.x,q.at.y,q.z);
for(let n=0;n<=800;n++){const t=1.6*n/800,q=at(t),p=v(q.bones.ball.frame.o),dist=mesh(p).distance-vectors.radiusM;penetration=Math.max(penetration,-dist,vectors.radiusM-p.y);
 if(t>=.24-1e-8&&t<=.25+1e-8){contact=Math.max(contact,Math.abs(dist));glyph=Math.max(glyph,toPoint(q.anchors["crossbar-strike"]).distanceTo(mesh(p).point));}
 if(vectors.floorContactsS.some(([start,end])=>t>=start&&t<=end))ground=Math.max(ground,Math.abs(vectors.radiusM-p.y));
 for(const name of ["sleeve-right","sleeve-left","lug-right","lug-left"])support=Math.max(support,toPoint(q.anchors[name]).distanceTo(toPoint(refs.anchors[name])));
 if(t>=1.15){const axis=q.bones["ball-markings"].frame.u,arc=Math.atan2(axis.y,axis.x)*vectors.radiusM;roll=Math.max(roll,Math.abs(arc-(-.65-p.x)));}
}
console.log({parabola,horizontal,contact,penetration,ground,support,roll,glyph});
if(parabola>vectors.maxTrajectoryErrorM||horizontal>vectors.maxTrajectoryErrorM||contact>vectors.maxMeshContactErrorM||penetration>vectors.maxMeshContactErrorM||ground>1e-6||support>vectors.maxSupportMotionM||roll>1e-6||glyph>.00001)process.exitCode=1;