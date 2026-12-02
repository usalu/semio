/** 🔩 Locates each stand pivot against the rigid mounting frame. */
import { readFileSync,writeFileSync } from "node:fs";
import { join,resolve } from "node:path";
import { Triangle,Vector3,Ray } from "three";
import v from "./vehicle-stand-vectors.json";
const root=resolve(import.meta.dir,"../../../../../../../");
const staffage=join(root,"🎓️teaching/🏛️architecture/🧍️staffage");
const {solidOf}=await import(join(staffage,"🔨️modules/🧊️volume/🟦️.ts"));
const {tessellateSolid}=await import(join(root,"🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts"));
const read=p=>JSON.parse(readFileSync(p,"utf8"));
const results=[];
for(const test of v.assets){
 const folder=join(staffage,"🗂️catalog",test.categoryFolder??"🚜️vehicles",test.asset),asset=read(join(folder,"🔣️.json")).asset;
 const stand=asset.rig.bones.find(b=>b.id==="stand");
 for(const style of v.styles){
  const r=read(join(folder,"🎭️styles",style,"🔣️.json")).rendition;
  for(const [scale,vol] of Object.entries(r.volumes)){
   const rigid=vol.body.filter(p=>p.bone===stand.parent);
   const mount=test.asset==="motor-scooter"?.062:.028;
   const targets=(process.argv[2]==="structural"?[0]:[-mount,mount]).map(z=>new Vector3(stand.x,stand.y,z));
   const brackets=rigid.filter(p=>p.id.startsWith("stand-mount-"));
   for(const bracket of brackets) targets.push(new Vector3(...bracket.sections.at(-1).at));
   const hits=targets.map(()=>({distance:Infinity,id:"",point:[]}));
   for(const p of rigid){
    const structural=/^(?:step-through-frame|rear-stay|tube-[0-6]|rear-triangle-(?:near|far)|down-tube|seat-mast|swan-neck|lower-rail|chainstay-[nlfr]|seatstay-[nlfr]|seat-tube|chainstay|chain-stay|step-through|battery-spine|seat-stalk|top-rail|down|stay-left|stay-right|footwell|running-board|footboard|step-floor)$/.test(p.id);
    if(process.argv[2]==="structural" && !structural)continue;
    const g=tessellateSolid(solidOf(p,p.material),{chordM:.0003,minSegments:16,maxSegments:48});
    const verts=[];
    for(let i=0;i<g.positions.length;i+=3)verts.push(new Vector3(g.positions[i],g.positions[i+1],-g.positions[i+2]));
    for(const [j,target] of targets.entries()){
     if(j>=2&&!structural)continue;
     const ray=new Ray(target,new Vector3(.87432,.342,.241).normalize()),times=[];
     for(let i=0;i<g.indices.length;i+=3){
      const tri=new Triangle(verts[g.indices[i]],verts[g.indices[i+1]],verts[g.indices[i+2]]);
      const at=tri.closestPointToPoint(target,new Vector3()),distance=at.distanceTo(target);
      if(distance<hits[j].distance)hits[j]={id:p.id,distance,point:at.toArray()};
      const h=ray.intersectTriangle(tri.a,tri.b,tri.c,false,new Vector3());if(h)times.push(h.distanceTo(target));
     }
     times.sort((a,b)=>a-b);
     if(times.filter((n,i)=>!i||n-times[i-1]>1e-6).length%2)hits[j]={id:p.id,distance:0,point:target.toArray()};
    }
   }
   results.push({asset:test.asset,style,scale,hits});
  }
 }
}
writeFileSync(join(import.meta.dir,"🗑️generated",process.argv[2]==="baseline"?"stand-mount-before.json":process.argv[2]==="structural"?"stand-mount-structure.json":"stand-mount.json"),JSON.stringify(results,null,2));
const gap=Math.max(...results.flatMap(r=>r.hits.map(h=>h.distance)));console.log("Maximum pivot clearance",gap);
if(process.argv[2]!=="structural"&&gap>v.maxPivotClearanceM)process.exitCode=1;