/** 🛞 Independently measures rolling distance, active contact and the posed tyre tread. */
import {readFileSync, writeFileSync} from "node:fs";
import {resolve, join} from "node:path";
import {Vector3} from "three";
import v from "./fridge-wheel-vectors.json";
const root=resolve(import.meta.dir,"../../../../../../../"),base=join(root,"🎓️teaching/🏛️architecture/🧍️staffage");
const {evaluateDrawing}=await import(join(base,"🔨️modules/🧮️evaluation/🟦️.ts"));
const {solidOf}=await import(join(base,"🔨️modules/🧊️volume/🟦️.ts"));
const {tessellateSolid}=await import(join(root,"🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts"));
const folder=join(base,"🗂️catalog/🔌️appliances",v.asset),read=p=>JSON.parse(readFileSync(p,"utf8")),asset=read(join(folder,"🔣️.json")).asset;
const vec=p=>new Vector3(p.x,p.y,p.z),clips=[],treads=[];
for(const c of v.clips){
  const duration=asset.clips.find(k=>k.id===c.id).durationS;
  let previous,total=0,net=0,slip=0,hold=0,floor=0;
  for(let n=0;n<=800;n++){
    const t=duration*n/800,pose=evaluateDrawing(asset,{kind:"clip",clip:c.id,timeS:t}),axle=pose.bones[v.bone]??pose.bones[v.base];
    const current={o:vec(axle.frame.o),u:vec(axle.frame.u),w:vec(axle.frame.w)};
    for(const id of ["truck-wheel-l","truck-wheel-r"])floor=Math.max(floor,Math.abs(pose.anchors[id].at.y));
    if(previous){
      const travelled=current.o.x-previous.o.x,theta=Math.atan2(previous.u.clone().cross(current.u).dot(current.w),previous.u.dot(current.u));
      net+=travelled;total+=Math.abs(travelled);slip+=Math.abs(travelled+v.radiusM*theta);
      const mid=t-duration/1600;
      if(!c.motion.some(([a,b])=>mid>=a&&mid<=b))hold+=Math.abs(travelled);
    }
    previous=current;
  }
  clips.push({clip:c.id,net,total,slip,hold,floor,pass:slip<v.rollToleranceM&&hold<.0001&&Math.abs(net-c.netM)<.00001&&floor<.00001});
}
for(const style of ["realistic","aquarell","manga","goofy","futuristic","retro"]){
  const r=style==="realistic"?asset:read(join(folder,"🎭️styles",style,"🔣️.json")).rendition;
  for(const [scale,vol] of Object.entries(r.volumes)){
    const parts=vol.body.filter(q=>q.bone===v.bone&&q.material==="tyre-rubber");
    const rings=[[],[]];
    for(const part of parts){
      const mesh=tessellateSolid(solidOf(part,part.material),{chordM:.00003,minSegments:96,maxSegments:144});
      for(let i=0;i<mesh.positions.length;i+=3){
        const p=mesh.positions.slice(i,i+3);
        if(Math.abs(Math.abs(p[2])-v.widthCentreM)<.055)rings[p[2]<0?0:1].push(p);
      }
    }
    let error=0;
    for(const ring of rings)for(let i=0;i<257;i++){
      const angle=Math.PI*2*(i+.317)/257,c=Math.cos(angle),s=Math.sin(angle);
      let bottom=Infinity;
      for(const [x,y] of ring)bottom=Math.min(bottom,v.radiusM+c*y+s*x);
      error=Math.max(error,Math.abs(bottom));
    }
    treads.push({style,scale,error,pass:error<v.treadToleranceM});
  }
}
writeFileSync(join(import.meta.dir,"🗑️generated","fridge-wheel-"+(process.argv[2]??"live")+".json"),JSON.stringify({clips,treads}));
console.log(clips,treads.filter(t=>!t.pass));
if([...clips,...treads].some(q=>!q.pass))process.exitCode=1;
