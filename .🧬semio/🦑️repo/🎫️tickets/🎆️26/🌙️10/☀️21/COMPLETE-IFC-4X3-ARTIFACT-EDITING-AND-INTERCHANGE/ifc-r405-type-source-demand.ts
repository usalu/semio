/** 🛠️ Lets the Type geometry owner request STEP only for eligible authored solid items. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {planar,rotationSourceUpdates} from "./ifc-r404-rotation-source.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export {planar};
const geometry=dirname(planar),prototype=resolve(geometry,"../../🧪️prototype");
const app=resolve(prototype,"app.ts"),type=resolve(geometry,"certified-type-solid.ts"),edits=resolve(prototype,"source-edits.ts");
const hashes=new Map([
 [app,"11d2e85194a56a11543b80fd416d62f4f3188b177c74e0fb3754088686459e08"],
 [type,"a5ee882da63819b2dd06c71cee136bede2235919d8d7a7234d90723bde956bbe"],
]);
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function replace(text:string,anchor:string,result:string){
 assert.equal(text.split(anchor).length,2,anchor);
 return text.replace(anchor,()=>result);
}

/** 🎞️ Keeps Type source admission bounded and cancellable before original-file IO. */
export async function typeSourceDemandUpdates(){
 const r404=await Bun.file(resolve(import.meta.dirname,"🗑️generated/ifc-standalone-r404-plan.json")).text();
 assert.equal(hash(r404),"cf8abf236a37454cfaaf286b33c3181ad69b208e2d26e82b4b43ae88a319cf57");
 const beforeEdits=JSON.parse(r404).files[0].after;
 const liveEdits=await Bun.file(edits).text(),upstream=new Map<string,string>();
 if(hash(liveEdits)!==beforeEdits){
  const planned=await rotationSourceUpdates();
  for(const [file,source] of [...planned.upstream,...planned.delta])upstream.set(file,source);
 }
 const oldApp=upstream.get(app)??await Bun.file(app).text(),oldType=await Bun.file(type).text();
 assert.equal(hash(oldApp),hashes.get(app));
 assert.equal(hash(oldType),hashes.get(type));
 let editedType=replace(oldType,'import type {IfcIoControl} from "../step.ts";','import {ifcCheckpoint,type IfcIoControl} from "../step.ts";');
 editedType=replace(editedType,"source:string|undefined,baseline:Preview","readSource:string|undefined|(()=>Promise<string|undefined>),baseline:Preview");
 const start=editedType.indexOf(" if(!source||"),end=editedType.indexOf(" const exact=",start);
 assert.ok(start>0&&end>start);
 editedType=editedType.slice(0,start)+` if(!readSource||snapshot.entities.length>IFC_SOLID_SOURCE_MAX_ENTITIES)return baseline;
 const unsupported=baseline.diagnostics.filter(finding=>finding.code==="geometry.type-unsupported-item"&&finding.entityIds.length===3&&finding.entityIds[0]===typeId);
 if(!unsupported.length||unsupported.length>8)return baseline;
 const itemIds=new Set(unsupported.map(finding=>finding.entityIds[2]!)),solidIds=new Set<bigint>();
 for(let i=0;i<snapshot.entities.length&&itemIds.size;i++){
  if(i%256===0)await ifcCheckpoint(control,"type-solid-source-demand",i,snapshot.entities.length);
  const item=snapshot.entities[i]!;
  if(itemIds.delete(item.id)&&(item.name==="IFCADVANCEDBREP"||item.name==="IFCADVANCEDBREPWITHVOIDS"))solidIds.add(item.id);
 }
 if(!solidIds.size)return baseline;
 const eligible=unsupported.filter(finding=>solidIds.has(finding.entityIds[2]!));
 const source=typeof readSource==="function"?await readSource():readSource;
 control.signal?.throwIfAborted();
 if(!source||!hasIfcSolidSourceSize(source))return baseline;
`+editedType.slice(end);
 let editedApp=replace(oldApp,'import {IFC_SOLID_SOURCE_MAX_ENTITIES} from "../🚪️io/solid-source-limits.ts";\n',"");
 const guard=editedApp.indexOf("    if(snapshot.entities.length<=IFC_SOLID_SOURCE_MAX_ENTITIES"),stop=editedApp.indexOf("    const meshes = geometry.artifact ?? [];",guard);
 assert.ok(guard>0&&stop>guard);
 editedApp=editedApp.slice(0,guard)+`    geometry=await addCertifiedIfcTypeSolids(snapshot,slot.id,()=>check()?textureSource.read():Promise.resolve(undefined),geometry,control);
    if (!check()) return;
`+editedApp.slice(stop);
 return {upstream,delta:new Map([[type,editedType],[app,editedApp]])};
}

if(import.meta.main){
 const {upstream,delta}=await typeSourceDemandUpdates();
 const plan=[...delta].map(([file,source])=>({file:relative(process.cwd(),file),before:hashes.get(file)!,after:hash(source),bytes:Buffer.byteLength(source)}));
 await standaloneReleaseCommand({app,html:resolve(prototype,"index.html"),build:resolve(prototype,"build.ts"),
  scope:"ifc-standalone-type-solid-source-demand",updates:new Map([...upstream,...delta]),plan,planFile:"ifc-standalone-r405-plan.json"});
}
