/** 🌐 Composes convex native IFC shells with both certified preview entry points. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,relative,resolve,sep} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {integratedIfcPreview} from "./ifc-r378-integrated-preview.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";
import {readR372Ordinary} from "./ifc-r372-source-cut.ts";

const directory=dirname(appPath),geometry=resolve(directory,"../🚪️io/geometry");
const source=resolve(import.meta.dirname,"ifc-planar-convex-solid.ts");
const path=resolve(geometry,"planar-convex-solid.ts");
const helper=resolve(geometry,"closed-solid-preview.ts");
function once(text:string,before:string,after:string){
 assert.equal(text.split(before).length,2,before);
 return text.replace(before,()=>after);
}
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");

/** 🔏 Routes both exclusive preview owners through the complete native shell certificates. */
export async function planarConvexPreview(){
 const {updates}=await integratedIfcPreview();
 const proof=readFileSync(source,"utf8").replace(/^(import .*? from )"(\.[^"]+)";/gmu,(_line,head,reference:string)=>{
  const raw=relative(geometry,resolve(dirname(source),reference)).split(sep).join("/");
  return head+JSON.stringify(raw.startsWith(".")?raw:"./"+raw)+";";
 });
 const common=`import {certifyIfcAuthoredClosedSolid} from "./authored-closed-solid.ts";
import {certifyIfcPlanarConvexSolid} from "./planar-convex-solid.ts";
import type {IfcIoControl} from "../step.ts";

/** 🎯 Applies the complete spline-box and convex planar certificates without relaxing either. */
export async function certifyIfcPreviewSolid(source:string,item:bigint,control:IfcIoControl){
 try {
  return await certifyIfcAuthoredClosedSolid(source,item,control);
 } catch(error) {
  control.signal?.throwIfAborted();
  if(!(error instanceof Error)||!error.message.startsWith("ifc.brep.closed-solid."))throw error;
  return certifyIfcPlanarConvexSolid(source,item,control);
 }
}
`;
 for(const name of ["authored-solid-world.ts","certified-type-solid.ts"]){
  const target=resolve(geometry,name),body=updates.get(target)!;
  let next=once(body,'from "./authored-closed-solid.ts";','from "./closed-solid-preview.ts";').replaceAll("certifyIfcAuthoredClosedSolid","certifyIfcPreviewSolid");
  if(name==="authored-solid-world.ts")next=once(next,"if (faces.length !== 6)","if (faces.length < 4 || faces.length > 128)");
  else next=once(next,'!error.message.startsWith("ifc.brep.closed-solid.")','!error.message.startsWith("ifc.brep.closed-solid.")&&!error.message.startsWith("ifc.brep.planar-convex.")');
  updates.set(target,next);
 }
 updates.set(path,proof);
 updates.set(helper,common);
 const plan=Array.from(updates,([file,after])=>{
  const before=readR372Ordinary(file);
  assert.ok(Buffer.byteLength(file)<=256,file);
  return {file:relative(process.cwd(),file),before:before===undefined?null:hash(before),after:hash(after),bytes:Buffer.byteLength(after)};
 }).filter(row=>row.before!==row.after);
 return {updates,plan};
}

if(import.meta.main){
 const {updates,plan}=await planarConvexPreview();
 await standaloneReleaseCommand({
  app:appPath,html:resolve(directory,"index.html"),build:resolve(directory,"build.ts"),scope:"ifc-standalone-planar-convex-preview",
  updates,plan,planFile:"ifc-standalone-r380-plan.json",
 });
}
