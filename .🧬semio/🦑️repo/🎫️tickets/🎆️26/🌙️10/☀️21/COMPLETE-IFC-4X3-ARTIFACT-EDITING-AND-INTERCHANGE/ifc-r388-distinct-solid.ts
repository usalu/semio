/** ⚡ Reuses bounded IFC certificate preparation across distinct authored solids. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {basename,dirname,relative,resolve} from "node:path";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export const geometry=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry");
const app=resolve(geometry,"../../🧪️prototype/app.ts");
const hashes={
 "authored-closed-solid.ts":"125669648baed5966839665b25f551a71d09c04a1612c76435908c2d0a520685",
 "planar-convex-solid.ts":"094f387302734402c10840b1342514f5f76ba7c5784a2ba3471b8333142b84c7",
 "closed-solid-preview.ts":"da4e09709abe6ba2ff0e8f2ef2abdfb615677e3d1e1538e2ce25e27633ea7254",
 "authored-solid-world.ts":"e3d16c580063797889e30d88b093e95cec6145df37c40815adfdc7452db8c37d",
 "certified-type-solid.ts":"6f2a50ab627396e42cf61c40cbb65ca55a5b68b821a0226d9938d4eb8e1d1b75",
} as const;
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function once(text:string,before:string,after:string){
 assert.equal(text.split(before).length,2,before);
 return text.replace(before,()=>after);
}

/** 🪢 Composes the next source cut over the authenticated R387 install. */
export async function distinctSolidUpdates(){
 const updates=new Map<string,string>();
 for(const [name,expected] of Object.entries(hashes)){
  const path=resolve(geometry,name),source=await Bun.file(path).text();
  assert.equal(hash(source),expected,path);
  updates.set(path,source);
 }
 function patch(name:keyof typeof hashes,transform:(text:string)=>string){
  const path=resolve(geometry,name);
  updates.set(path,transform(updates.get(path)!));
 }
 function prepare(text:string,certify:string,create:string,label:string){
  const start=`export async function ${certify}(source:string,item:bigint,request:IfcIoControl={}){`;
  let result=once(text,start,`${start}
 return (await ${create}(source,request))(item);
}

/** ${label} */
export async function ${create}(source:string,request:IfcIoControl={}){
`);
  result=once(result," const entities=new Map(snapshot.entities.map(row=>[row.id,row]));",
   " const entities=new Map(snapshot.entities.map(row=>[row.id,row]));\n return (item:bigint)=>{\n control.signal?.throwIfAborted();");
  assert.ok(result.endsWith("\n}\n"));
  const body=result.indexOf(" return (item:bigint)=>{\n")+ " return (item:bigint)=>{\n".length;
  const nested=result.slice(body,-2).replace(/^ +/gmu,padding=>" "+padding);
  return result.slice(0,body)+nested+" };\n}\n";
 }
 patch("authored-closed-solid.ts",text=>prepare(text,"certifyIfcAuthoredClosedSolid","prepareIfcAuthoredClosedSolid",
  "📦 Prepares literal directions, coordinates and topology once for the authored box proof."));
 patch("planar-convex-solid.ts",text=>prepare(text,"certifyIfcPlanarConvexSolid","prepareIfcPlanarConvexSolid",
  "🧰 Prepares source literals and topology once for convex planar proofs."));
 patch("closed-solid-preview.ts",text=>{
  text=text.replaceAll("certifyIfcAuthoredClosedSolid","prepareIfcAuthoredClosedSolid").replaceAll("certifyIfcPlanarConvexSolid","prepareIfcPlanarConvexSolid");
  return once(text,` try {
  return await prepareIfcAuthoredClosedSolid(source,item,control);
 } catch(error) {
  control.signal?.throwIfAborted();
  if(!(error instanceof Error)||!error.message.startsWith("ifc.brep.closed-solid."))throw error;
  return prepareIfcPlanarConvexSolid(source,item,control);
 }
}`,` return createIfcPreviewSolidCertifier(source,control)(item);
}

/** 🔒 Keeps each proof's source literals and limits bound to one preview request. */
export function createIfcPreviewSolidCertifier(source:string,control:IfcIoControl){
 let box:ReturnType<typeof prepareIfcAuthoredClosedSolid>|undefined;
 let planar:ReturnType<typeof prepareIfcPlanarConvexSolid>|undefined;
 return async(item:bigint)=>{
  control.signal?.throwIfAborted();
  try{
   box??=prepareIfcAuthoredClosedSolid(source,control);
   return (await box)(item);
  }catch(error){
   control.signal?.throwIfAborted();
   if(!(error instanceof Error)||!error.message.startsWith("ifc.brep.closed-solid."))throw error;
   planar??=prepareIfcPlanarConvexSolid(source,control);
   return (await planar)(item);
  }
 };
}`);
 });
 patch("authored-solid-world.ts",text=>{
  text=once(text,"import { certifyIfcPreviewSolid }","import { createIfcPreviewSolidCertifier }");
  text=once(text," const proofs = new Map<bigint,ReturnType<typeof certifyIfcPreviewSolid>>();",
   " const certify=createIfcPreviewSolidCertifier(source,control);\n const proofs=new Map<bigint,ReturnType<typeof certify>>();");
  return once(text,"proof=certifyIfcPreviewSolid(source,item.id,control);","proof=certify(item.id);");
 });
 patch("certified-type-solid.ts",text=>{
  text=once(text,"import {certifyIfcPreviewSolid}","import {createIfcPreviewSolidCertifier}");
  text=once(text," for(const finding of eligible){"," const certify=createIfcPreviewSolidCertifier(source,control);\n for(const finding of eligible){");
  return once(text,"await certifyIfcPreviewSolid(source,item,control)","await certify(item)");
 });
 return updates;
}

if(import.meta.main){
 const updates=await distinctSolidUpdates(),root=dirname(app);
 const plan=[...updates].map(([path,text])=>({file:relative(process.cwd(),path),before:hashes[basename(path) as keyof typeof hashes],after:hash(text),bytes:Buffer.byteLength(text)}));
 await standaloneReleaseCommand({app,html:resolve(root,"index.html"),build:resolve(root,"build.ts"),
  scope:"ifc-standalone-distinct-solid-preview",updates,plan,planFile:"ifc-standalone-r388-plan.json"});
}
