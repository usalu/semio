/** ⚖️ Adds exact trimming of simple concave IFC AdvancedFace loops. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {geometry,reentrantSolidUpdates} from "./ifc-r391-reentrant-solid.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export const planar=resolve(geometry,"planar-convex-solid.ts");
const app=resolve(geometry,"../../🧪️prototype/app.ts");
const previous="ae3d5e87006e705380b66b01478395c7f7a1b459cf306045c082701e4b5c3163";
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function once(text:string,before:string,after:string){
 assert.equal(text.split(before).length,2,before);
 return text.replace(before,()=>after);
}

/** 🪨 Keeps the exact planar and closed-shell proofs while triangulating the authored concavity. */
export async function concaveFaceUpdates(){
 let source=await Bun.file(planar).text();
 const updates=hash(source)===previous?new Map<string,string>():await reentrantSolidUpdates();
 source=updates.get(planar)??source;
 assert.equal(hash(source),previous);
 source=once(source,"  for(const faceRef of list(shell.args[0],4,128)){",
  "  let concave=false;\n  for(const faceRef of list(shell.args[0],4,128)){");
 source=once(source,`   const normal=(boolean(face.args[2])?axis:axis.map(value=>-value)) as Exact;
   for(let i=0;i<ring.length;i++){`,`   const normal=(boolean(face.args[2])?axis:axis.map(value=>-value)) as Exact;
   let convex=true;
   for(let i=0;i<ring.length;i++){`);
 source=once(source,'    if(ring.some(id=>inner(normal,cross(outgoing,vector(a,vertexAt(id))))<0n))return refuse("face-winding");',`    if(ring.some(id=>inner(normal,cross(outgoing,vector(a,vertexAt(id))))<0n)){
     if(requireSupportingPlanes)return refuse("face-winding");
     convex=false;
    }`);
 source=once(source,`   if(remainder<=0n)return refuse("face-winding");
   const live=[...ring],triangles:[bigint,bigint,bigint][]=[];`,`   if(remainder<=0n)return refuse("face-winding");
   if(!convex){
    concave=true;
    await ifcCheckpoint(control,"certified-concave-face",faces.size+1,128);
    if(!simplePlanarRing(ring,vertexAt,area))return refuse("face-trim");
   }
   const live=[...ring],triangles:[bigint,bigint,bigint][]=[];`);
 source=once(source,"     if(part>0n&&part<remainder){",`     if(part<=0n||part>=remainder)continue;
     const covered=!convex&&live.some(id=>id!==a&&id!==b&&id!==c&&
      area(a,b,id)>=0n&&area(b,c,id)>=0n&&area(c,a,id)>=0n);
     if(!covered){`);
 source=once(source,"  if(coplanar||reentrant){","  if(coplanar||reentrant||concave){");
 source=once(source,"   await validateClosedShell(positions,triangles,control,reentrant);",
  "   await validateClosedShell(positions,triangles,control,reentrant||concave);");
 source+=`
/** 📐 Rejects nonadjacent intersections or touches in exact coordinates on the source plane. */
function simplePlanarRing(ring:readonly bigint[],point:(id:bigint)=>Exact,turn:(a:bigint,b:bigint,c:bigint)=>bigint){
 const opposite=(a:bigint,b:bigint)=>a<0n&&b>0n||a>0n&&b<0n;
 const within=(a:bigint,b:bigint,c:bigint)=>{
  const origin=point(a),axis=vector(origin,point(b)),offset=inner(axis,vector(origin,point(c)));
  return offset>=0n&&offset<=inner(axis,axis);
 };
 for(let i=0;i<ring.length;i++){
  const a=ring[i]!,b=ring[(i+1)%ring.length]!;
  for(let j=i+2;j<ring.length;j++){
   if(i===0&&j===ring.length-1)continue;
   const c=ring[j]!,d=ring[(j+1)%ring.length]!;
   const ac=turn(a,b,c),ad=turn(a,b,d),ca=turn(c,d,a),cb=turn(c,d,b);
   if(opposite(ac,ad)&&opposite(ca,cb))return false;
   if(ac===0n&&within(a,b,c)||ad===0n&&within(a,b,d)||
      ca===0n&&within(c,d,a)||cb===0n&&within(c,d,b))return false;
  }
 }
 return true;
}
`;
 updates.set(planar,source);
 return updates;
}

if(import.meta.main){
 const updates=await concaveFaceUpdates(),root=dirname(app),source=updates.get(planar)!;
 const plan=[{file:relative(process.cwd(),planar),before:previous,after:hash(source),bytes:Buffer.byteLength(source)}];
 await standaloneReleaseCommand({app,html:resolve(root,"index.html"),build:resolve(root,"build.ts"),
  scope:"ifc-standalone-concave-face-preview",updates,plan,planFile:"ifc-standalone-r392-plan.json"});
}
