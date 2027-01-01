/** 🔶 Preserves authored collinear subdivisions in closed convex IFC shells. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {planarLinePreview} from "./ifc-planar-line-preview.ts";
import {readR372Ordinary} from "./ifc-r372-source-cut.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=dirname(appPath),proof=resolve(directory,"../🚪️io/geometry/planar-convex-solid.ts");
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function once(text:string,before:string,after:string){
 assert.equal(text.split(before).length,2,before);
 return text.replace(before,()=>after);
}

/** 🪚 Retains original shell edges while emitting only positive-area triangles. */
export async function subdividedPlanarPreview(){
 const {updates}=await planarLinePreview();
 let text=updates.get(proof)!;
 text=once(text,'  if(!(ifcNumber(magnitude)>0)||!zero(cross(tangent,direction))||inner(tangent,direction)<=0n)',
  '  if(!(magnitude.kind==="integer"?magnitude.value>0n:ifcNumber(magnitude)>0)||!zero(cross(tangent,direction))||inner(tangent,direction)<=0n)');
 text=once(text,` const faces=new Map<bigint,{ids:Set<bigint>;ring:bigint[];normal:Exact;origin:Exact}>();`,
  ` const faces=new Map<bigint,{ids:Set<bigint>;triangles:[bigint,bigint,bigint][];normal:Exact;origin:Exact}>();`);
 text=once(text,`  for(let i=0;i<ring.length;i++){
   const a=vertexAt(ring[i]!),b=vertexAt(ring[(i+1)%ring.length]!);
   if(ring.some((id,j)=>j!==i&&j!==(i+1)%ring.length&&inner(normal,cross(vector(a,b),vector(a,vertexAt(id))))<=0n))return refuse("face-winding");
  }
  faces.set(face.id,{ids,ring,normal,origin});`,`  for(let i=0;i<ring.length;i++){
   const a=vertexAt(ring[i]!),b=vertexAt(ring[(i+1)%ring.length]!);
   const p=vertexAt(ring[(i+ring.length-1)%ring.length]!),incoming=vector(p,a),outgoing=vector(a,b);
   if(zero(cross(incoming,outgoing))&&inner(incoming,outgoing)<=0n)return refuse("face-winding");
   if(ring.some(id=>inner(normal,cross(outgoing,vector(a,vertexAt(id))))<0n))return refuse("face-winding");
  }
  const area=(a:bigint,b:bigint,c:bigint)=>{
   const start=vertexAt(a);
   return inner(normal,cross(vector(start,vertexAt(b)),vector(start,vertexAt(c))));
  };
  let remainder=0n;
  for(let i=1;i<ring.length-1;i++)remainder+=area(ring[0]!,ring[i]!,ring[i+1]!);
  if(remainder<=0n)return refuse("face-winding");
  const live=[...ring],triangles:[bigint,bigint,bigint][]=[];
  for(let count=live.length;count>3;count--){
   let selected=-1;
   for(let offset=0;offset<count;offset++){
    const i=(offset+1)%count;
    const a=live[(i+count-1)%count]!,b=live[i]!,c=live[(i+1)%count]!,part=area(a,b,c);
    if(part>0n&&part<remainder){
     triangles.push([a,b,c]);
     remainder-=part;
     selected=i;
     break;
    }
   }
   if(selected<0)return refuse("face-trim");
   live.splice(selected,1);
  }
  const tail:[bigint,bigint,bigint]=[live[0]!,live[1]!,live[2]!];
  if(area(...tail)!==remainder)return refuse("face-trim");
  triangles.push(tail);
  faces.set(face.id,{ids,triangles,normal,origin});`);
 text=once(text,` for(const {ring,normal} of faces.values()){
  const first=index.get(ring[0]!)!,a=positions[first]!,direction=normal.map(Number);
  for(let i=1;i<ring.length-1;i++){
   const middle=index.get(ring[i]!)!,last=index.get(ring[i+1]!)!;
   const u=positions[middle]!`,` for(const {triangles:faceTriangles,normal} of faces.values()){
  const direction=normal.map(Number);
  for(const [one,two,three] of faceTriangles){
   const first=index.get(one)!,middle=index.get(two)!,last=index.get(three)!,a=positions[first]!;
   const u=positions[middle]!`);
 updates.set(proof,text);
 const plan=Array.from(updates,([file,after])=>{
  const before=readR372Ordinary(file);
  assert.ok(Buffer.byteLength(file)<=256,file);
  return {file:relative(process.cwd(),file),before:before===undefined?null:hash(before),after:hash(after),bytes:Buffer.byteLength(after)};
 }).filter(row=>row.before!==row.after);
 return {updates,plan};
}

if(import.meta.main){
 const {updates,plan}=await subdividedPlanarPreview();
 await standaloneReleaseCommand({
  app:appPath,html:resolve(directory,"index.html"),build:resolve(directory,"build.ts"),scope:"ifc-standalone-subdivided-planar-preview",
  updates,plan,planFile:"ifc-standalone-r385-plan.json",
 });
}
