/** 🧱 Certifies a reentrant single shell with authored convex planar IFC faces. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export const geometry=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry");
const app=resolve(geometry,"../../🧪️prototype/app.ts");
const hashes={
 "planar-convex-solid.ts":"c2c6f14e558d86e7b23f3ebcefd988417e514c5af8be4dfc85df2a841f8ab1eb",
 "closed-solid-preview.ts":"8e15f92c36c472cd35615ca12575fd1305402f0703713deee14a084d009a9fa4",
} as const;
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function once(text:string,before:string,after:string){
 assert.equal(text.split(before).length,2,before);
 return text.replace(before,()=>after);
}

/** 🪢 Adds non-convex shell admission under exact connectivity and complete mesh validation. */
export async function reentrantSolidUpdates(){
 const updates=new Map<string,string>();
 for(const [name,expected] of Object.entries(hashes)){
  const path=resolve(geometry,name),source=await Bun.file(path).text();
  assert.equal(hash(source),expected,path);
  updates.set(path,source);
 }
 const path=resolve(geometry,"planar-convex-solid.ts");
 let planar=updates.get(path)!;
 planar=once(planar,`export async function prepareIfcPlanarConvexSolid(source:string,request:IfcIoControl={},owner=new IfcExactSolidInput(source,request)){`,
  `export async function prepareIfcPlanarConvexSolid(source:string,request:IfcIoControl={},owner=new IfcExactSolidInput(source,request)){
 return preparePlanarSolid(source,request,owner,true);
}

/** 🧱 Prepares exact planar faces for one closed, possibly reentrant shell. */
export async function prepareIfcPlanarClosedSolid(source:string,request:IfcIoControl,owner:IfcExactSolidInput){
 return preparePlanarSolid(source,request,owner,false);
}

async function preparePlanarSolid(source:string,request:IfcIoControl,owner:IfcExactSolidInput,requireSupportingPlanes:boolean){`);
 planar=once(planar,"  let coplanar=false;","  let coplanar=false,reentrant=false;");
 planar=once(planar,'    if(distance>0n)return refuse("non-convex-shell");',`    if(distance>0n){
     if(requireSupportingPlanes)return refuse("non-convex-shell");
     reentrant=true;
    }`);
 planar=once(planar,'  if(coplanar)await validateCoplanarClosure(positions,triangles,control);',`  if(coplanar||reentrant){
   if(!isSingleClosedShell(edges.values(),vertices.size))return refuse("disconnected-shell");
   let volume=0n;
   for(const face of faces.values())for(const [a,b,c] of face.triangles)
    volume+=inner(vertexAt(a),cross(vertexAt(b),vertexAt(c)));
   if(volume<=0n)return refuse("outward");
   await validateClosedShell(positions,triangles,control,reentrant);
  }`);
 planar=once(planar,`/** 🧭 Checks that the coplanar facets form a closed, consistently oriented, disjoint surface. */
async function validateCoplanarClosure(positions:Point[],triangles:Point[],control:IfcIoControl){`,`function isSingleClosedShell(rows:Iterable<{edge:Edge}>,vertices:number){
 const links=new Map<bigint,bigint[]>();
 for(const {edge:{start,end}} of rows){
  const from=links.get(start)??[],to=links.get(end)??[];
  from.push(end);to.push(start);
  links.set(start,from);links.set(end,to);
 }
 const seen=new Set<bigint>(),first=links.keys().next().value;
 if(first===undefined)return false;
 const pending=[first];
 while(pending.length){
  const vertex=pending.pop()!;
  if(seen.has(vertex))continue;
  seen.add(vertex);
  pending.push(...links.get(vertex)!);
 }
 return seen.size===vertices;
}

/** 🧭 Checks an oriented planar shell with the bounded complete solid kernel. */
async function validateClosedShell(positions:Point[],triangles:Point[],control:IfcIoControl,reentrant:boolean){`);
 planar=once(planar,'const limit=1_048_576,phase="certified-coplanar-solid";','const limit=1_048_576,phase=reentrant?"certified-reentrant-solid":"certified-coplanar-solid";');
 planar=once(planar,'return refuse("coplanar-intersection")','return refuse(reentrant?"reentrant-intersection":"coplanar-intersection")');
 planar=once(planar,'return refuse("coplanar-budget")','return refuse(reentrant?"reentrant-budget":"coplanar-budget")');
 updates.set(path,planar);
 const closed=resolve(geometry,"closed-solid-preview.ts");
 updates.set(closed,updates.get(closed)!.replaceAll("prepareIfcPlanarConvexSolid","prepareIfcPlanarClosedSolid")
  .replace("convex planar certificates","closed planar certificates"));
 return updates;
}

if(import.meta.main){
 const updates=await reentrantSolidUpdates(),root=dirname(app);
 const plan=[...updates].map(([path,text])=>({file:relative(process.cwd(),path),before:hashes[path.slice(geometry.length+1) as keyof typeof hashes],after:hash(text),bytes:Buffer.byteLength(text)}));
 await standaloneReleaseCommand({app,html:resolve(root,"index.html"),build:resolve(root,"build.ts"),
  scope:"ifc-standalone-reentrant-shell-preview",updates,plan,planFile:"ifc-standalone-r391-plan.json"});
}
