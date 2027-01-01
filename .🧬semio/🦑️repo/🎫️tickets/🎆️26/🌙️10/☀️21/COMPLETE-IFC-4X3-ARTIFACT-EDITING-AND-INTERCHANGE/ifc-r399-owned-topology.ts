/** 🧰 Shares one exact STEP topology owner across native Model and Type proof preparation. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {planar} from "./ifc-r396-combined.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export {planar};
const geometry=dirname(planar),app=resolve(geometry,"../../🧪️prototype/app.ts");
const input=resolve(geometry,"ifc-exact-solid-input.ts"),closed=resolve(geometry,"closed-solid-preview.ts");
const type=resolve(geometry,"certified-type-solid.ts"),world=resolve(geometry,"authored-solid-world.ts");
const prior=new Map([
 [input,"57cd6a4565f51bc08d8cb3324c29a28b8a7dfa468b8954a2fdf7fa2301532f84"],
 [closed,"0b6061f3e1175619f19a224c96bd3b732940c6fd0b36c1ce03ee55564d897f44"],
 [type,"a3c6268c442110f763dc8507e3f9315e468a957a12f2357adf8d51be90e89a07"],
 [world,"5f98ac6a44e13e47ee2f4f1cb722f6c6835c5ac970576e2e6a53a08168ce87ef"],
]);
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function once(text:string,before:string,after:string){
 assert.equal(text.split(before).length,2,before);
 return text.replace(before,()=>after);
}

/** 🪢 Binds exact literals, topology, placement and appearance to the same parsed STEP revision. */
export async function ownedTopologyUpdates(){
 const updates=new Map<string,string>();
 for(const [path,pin] of prior){
  const source=await Bun.file(path).text();
  assert.equal(hash(source),pin,path);
  updates.set(path,source);
 }
 const replace=(path:string,before:string,after:string)=>updates.set(path,once(updates.get(path)!,before,after));
 replace(input,"import type {IfcEntity}","import type {IfcEntity,IfcSnapshot}");
 replace(input," #pending:Promise<Input>|undefined;"," #pending:Promise<Input>|undefined;\n #topology:Promise<IfcSnapshot>|undefined;");
 replace(input,` static read(owner:IfcExactSolidInput,source:string,request:IfcIoControl){
  request.signal?.throwIfAborted();
  if(owner.#source!==source||owner.#request!==request)throw Error("ifc.brep.exact-input.owner");
  return owner.#pending??=readInput(source,request);
 }`,` /** 🗺️ Exposes the same bounded IFC graph to trusted source ownership checks. */
 static topology(owner:IfcExactSolidInput,source:string,request:IfcIoControl){
  request.signal?.throwIfAborted();
  if(owner.#source!==source||owner.#request!==request)throw Error("ifc.brep.exact-input.owner");
  return owner.#topology??=parseIfc4x3Step(source,ifcSolidInputControl(request));
 }
 static read(owner:IfcExactSolidInput,source:string,request:IfcIoControl){
  const topology=IfcExactSolidInput.topology(owner,source,request);
  return owner.#pending??=readInput(source,request,topology);
 }`);
 replace(input,`async function readInput(source:string,request:IfcIoControl):Promise<Input>{
 const control=ifcSolidInputControl(request);
 const snapshot=await parseIfc4x3Step(source,control);`,
 `async function readInput(source:string,request:IfcIoControl,topology:Promise<IfcSnapshot>):Promise<Input>{
 const control=ifcSolidInputControl(request);
 const snapshot=await topology;`);
 replace(closed,`export function createIfcPreviewSolidCertifier(source:string,control:IfcIoControl){
 const input=new IfcExactSolidInput(source,control);`,
 `export function createIfcPreviewSolidCertifier(source:string,control:IfcIoControl,input=new IfcExactSolidInput(source,control)){`);
 replace(world,'import { parseIfc4x3Step, ifcCheckpoint, type IfcIoControl } from "../step.ts";',
  'import { ifcCheckpoint, type IfcIoControl } from "../step.ts";\nimport { IfcExactSolidInput } from "./ifc-exact-solid-input.ts";');
 replace(world," const snapshot = await parseIfc4x3Step(source, control);",
  " const exact=new IfcExactSolidInput(source,control);\n const snapshot=await IfcExactSolidInput.topology(exact,source,control);");
 replace(world,"createIfcPreviewSolidCertifier(source,control);","createIfcPreviewSolidCertifier(source,control,exact);");
 replace(type,'import {parseIfc4x3Step,type IfcIoControl} from "../step.ts";',
  'import type {IfcIoControl} from "../step.ts";\nimport {IfcExactSolidInput} from "./ifc-exact-solid-input.ts";');
 replace(type," const parsed=await parseIfc4x3Step(source,control);",
  " const exact=new IfcExactSolidInput(source,control);\n const parsed=await IfcExactSolidInput.topology(exact,source,control);");
 replace(type,"createIfcPreviewSolidCertifier(source,control);","createIfcPreviewSolidCertifier(source,control,exact);");
 return updates;
}

if(import.meta.main){
 const updates=await ownedTopologyUpdates(),root=dirname(app);
 const plan=[...updates].map(([file,source])=>({
  file:relative(process.cwd(),file),before:prior.get(file)!,after:hash(source),bytes:Buffer.byteLength(source),
 }));
 await standaloneReleaseCommand({app,html:resolve(root,"index.html"),build:resolve(root,"build.ts"),
  scope:"ifc-standalone-owned-topology",updates,plan,planFile:"ifc-standalone-r399-plan.json"});
}
