/** ⚖️ Adds certified coplanar splits to the bounded convex AdvancedBrep path. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export const planar=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry/planar-convex-solid.ts");
const app=resolve(dirname(planar),"../../🧪️prototype/app.ts");
const previous="f2478b8c5545116b10715b614ff1ea25e972861b411b8658fe40a3b3dc8e4583";
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function once(text:string,before:string,after:string){
 assert.equal(text.split(before).length,2,before);
 return text.replace(before,()=>after);
}

/** 🪨 Uses exact support planes first, then checks the admitted coplanar mesh cooperatively. */
export async function coplanarSolidUpdates(){
 let source=await Bun.file(planar).text();
 assert.equal(hash(source),previous);
 source=once(source,'import {ifcNumber, parseIfc4x3Step, type IfcIoControl} from "../step.ts";',
  'import {ifcCheckpoint, ifcNumber, parseIfc4x3Step, type IfcIoControl} from "../step.ts";\nimport {validateOwnedIfcPreviewSolidSteps} from "../../../../../../📐️geometry/🧊️boolean/🟦️.ts";');
 source=once(source," return (item:bigint)=>{"," return async(item:bigint)=>{");
 source=once(source,`  for(const {ids,normal,origin} of faces.values()){
   control.signal?.throwIfAborted();
   if([...vertices].some(([id,point])=>!ids.has(id)&&inner(normal,vector(origin,point))>=0n))return refuse("non-convex-shell");
  }`,`  let coplanar=false;
  for(const {ids,normal,origin} of faces.values()){
   control.signal?.throwIfAborted();
   for(const [id,point] of vertices){
    if(ids.has(id))continue;
    const distance=inner(normal,vector(origin,point));
    if(distance>0n)return refuse("non-convex-shell");
    if(distance===0n)coplanar=true;
   }
  }`);
 source=once(source,
  '  if((positions.length+triangles.length)*3>(request.maxValues??10_000_000))return refuse("output-budget");',
  `  if((positions.length+triangles.length)*3>(request.maxValues??10_000_000))return refuse("output-budget");
  if(coplanar)await validateCoplanarClosure(positions,triangles,control);`);
 source+=`
/** 🧭 Checks that the coplanar facets form a closed, consistently oriented, disjoint surface. */
async function validateCoplanarClosure(positions:Point[],triangles:Point[],control:IfcIoControl){
 const min=axes.map(axis=>Math.min(...positions.map(point=>point[axis])));
 const span=Math.max(...axes.map(axis=>Math.max(...positions.map(point=>point[axis]))-min[axis]!));
 if(!(span>0)||!Number.isFinite(span))return refuse("coordinate-range");
 const vertices=positions.map(point=>point.map((value,axis)=>(value-min[axis]!)/span) as Point);
 const steps=validateOwnedIfcPreviewSolidSteps({vertices,triangles});
 const limit=1_048_576,phase="certified-coplanar-solid";
 const advance=()=>{
  try{return steps.next();}
  catch(error){
   if(error instanceof Error&&error.message.startsWith("boolean-"))return refuse("coplanar-intersection");
   throw error;
  }
 };
 const progress=async(completed:number)=>{
  try{await ifcCheckpoint(control,phase,completed,limit);}
  catch(error){control.signal?.throwIfAborted();throw error;}
 };
 let work=0;
 try{
  await progress(0);
  while(!advance().done){
   if(++work>limit)return refuse("coplanar-budget");
   if(work%512===0)await progress(work);
  }
  await progress(limit);
 }finally{steps.return();}
}
`;
 return new Map([[planar,source]]);
}

if(import.meta.main){
 const updates=await coplanarSolidUpdates(),root=dirname(app),source=updates.get(planar)!;
 const plan=[{file:relative(process.cwd(),planar),before:previous,after:hash(source),bytes:Buffer.byteLength(source)}];
 await standaloneReleaseCommand({app,html:resolve(root,"index.html"),build:resolve(root,"build.ts"),
  scope:"ifc-standalone-coplanar-solid-preview",updates,plan,planFile:"ifc-standalone-r389-plan.json"});
}
