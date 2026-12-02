/** 🚌 Measures tyre and chassis clearance during the authored kneel with native meshes. */
import { readFileSync,writeFileSync } from "node:fs";
import { join,resolve } from "node:path";
import Ajv from "ajv";
import { Vector3 } from "three";
import v from "./bus-style-vectors.json";
const root=resolve(import.meta.dir,"../../../../../../../");
const staffage=join(root,"🎓️teaching/🏛️architecture/🧍️staffage");
const { evaluateDrawing }=await import(join(staffage,"🔨️modules/🧮️evaluation/🟦️.ts"));
const { solidOf }=await import(join(staffage,"🔨️modules/🧊️volume/🟦️.ts"));
const { tessellateSolid }=await import(join(root,"🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts"));
const read=(p:string)=>JSON.parse(readFileSync(p,"utf8"));
const folder=join(staffage,"🗂️catalog/🚜️vehicles/city-bus");
const {asset}=read(join(folder,"🔣️.json"));
const points=(solid)=>{const positions=tessellateSolid(solidOf(solid,solid.material),{chordM:.0002,minSegments:32,maxSegments:80}).positions;const out=[];for(let i=0;i<positions.length;i+=3)out.push(new Vector3(positions[i],positions[i+1],-positions[i+2]));return out;};

const main=read(join(staffage,"🧬️schema/🔣️.json")),styleSchema=read(join(staffage,"🧬️schema/🎭️style/🔣️.json"));
const validate=new Ajv({strict:false}).addSchema(main).addSchema(styleSchema).compile({$ref:styleSchema.$id+"#/$defs/RenditionDocument"});
const results=[];
for(const style of ["aquarell","futuristic","goofy","manga","retro"]) {
 const document=read(join(folder,"🎭️styles",style,"🔣️.json"));
 if(!validate(document))throw Error(JSON.stringify(validate.errors));
 const r=document.rendition;
 for(const [scale,volume] of Object.entries(r.volumes)) {
  const solids=volume.body.filter(s=>(s.bone.startsWith("wheel-")&&s.material==="rubber")||s.bone==="body");
  const tyreIds=new Set(solids.filter(p=>p.bone.startsWith("wheel-")).map(p=>p.id));
  const drawings=Object.entries(r.representations[scale]?.geometry??{}).map(([view,shapes])=>[view,shapes.filter(p=>tyreIds.has(p.id)).map(p=>p.kind==="poly"?{...p,kind:"extrude",material:"rubber",profile:p.points,plane:"xy",from:p.solid.z0,to:p.solid.z1}:{...p,material:"rubber"})]);
  for(const [view,items] of [["volume",solids],...drawings]) {
  const groups=items.map(s=>({id:s.id,bone:s.bone,points:points(s)}));
  const ranges={};
  for(const name of ["wheel-f","wheel-r"]) {
   const rim=groups.filter(g=>g.bone===name).flatMap(g=>g.points).filter(p=>Math.hypot(p.x,p.y)>.46);
   const right=rim.filter(p=>p.z>0);ranges[name]=[Math.min(...right.map(p=>p.z)),Math.max(...right.map(p=>p.z))];
  }
  const centres = groups.filter(g=>g.bone!=="body").map(g=>{const rim=g.points.filter(p=>Math.hypot(p.x,p.y)>.46);return {bone:g.bone,at:(Math.min(...rim.map(p=>p.z))+Math.max(...rim.map(p=>p.z)))/2};});
  const times=v.timesS;
  const frames=times.map(timeS=>{
   const pose=evaluateDrawing(asset,{kind:"clip",clip:v.clip,timeS});
   const low={front:Infinity,rear:Infinity,body:Infinity};
   for(const g of groups) {
    const f=pose.bones[g.bone].frame;
    const min=Math.min(...g.points.map(p=>f.o.y+p.x*f.u.y+p.y*f.v.y+p.z*f.w.y));
    const key=g.bone==="body"?"body":g.bone==="wheel-f"?"front":"rear";
    low[key]=Math.min(low[key],min);
   }
   return {timeS,...low};
  });
  const tracks=[["wheel-f",v.frontCentresM],["wheel-r",v.rearCentresM]].every(([bone,expected])=>expected.every(z=>centres.some(c=>c.bone===bone&&Math.abs(z-c.at)<=v.trackToleranceM)));
  const road=frames.every(f=>Math.abs(f.front)<=v.roadToleranceM&&Math.abs(f.rear)<=v.roadToleranceM&&(view!=="volume"||f.body>0));
  results.push({style,scale,view,ranges,centres,frames,pass:tracks&&road});
  }
 }
}
writeFileSync(join(import.meta.dir,"🗑️generated",process.argv[2]==="baseline"?"bus-style-before.json":"bus-style.json"),JSON.stringify(results,null,2));
const failures=results.filter(x=>!x.pass).length;
console.log(results.length,"bus style/scale checks;",failures,"failed");
if(failures) process.exitCode=1;