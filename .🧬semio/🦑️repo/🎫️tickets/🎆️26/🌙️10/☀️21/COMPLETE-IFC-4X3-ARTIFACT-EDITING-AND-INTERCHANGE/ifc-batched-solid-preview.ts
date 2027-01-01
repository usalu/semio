/** ⚡ Shares source admission across certified occurrences of the same native IFC solid. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {faceStyledSolidPreview} from "./ifc-face-styled-solid-preview.ts";
import {readR372Ordinary} from "./ifc-r372-source-cut.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=dirname(appPath),geometry=resolve(directory,"../🚪️io/geometry");
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function once(text:string,before:string,after:string){
 assert.equal(text.split(before).length,2,before);
 return text.replace(before,()=>after);
}

/** 🪢 Binds shared parsing and certifications to one cancellable original source revision. */
export async function batchedSolidPreview(){
 const {updates}=await faceStyledSolidPreview();
 const world=resolve(geometry,"authored-solid-world.ts"),placed=resolve(geometry,"certified-placed-preview.ts");
 let source=updates.get(world)!;
 source=once(source,'import type { IfcValue } from "../../🧬️schema/📸️snapshot/🟦️.ts";',
  'import type { IfcSnapshot, IfcValue } from "../../🧬️schema/📸️snapshot/🟦️.ts";\nimport { equalIfcValueSteps, runIfcEditAsync } from "../../🧬️schema/🔺️diff/🟦️.ts";');
 source=once(source,`/** 🧭 Projects the complete proved solid into the authored world coordinates. */
export async function readIfcAuthoredSolidWorld(source: string, productId: bigint, options: Options) {
  const { signal, current, progress } = options;
  const guard = () => { signal.throwIfAborted(); current(); };
  guard();
  if (source.length > 250000 || new TextEncoder().encode(source).length > 250000 || productId <= 0n) {
    throw Error("ifc.brep.cap-input");
  }
  const control: IfcIoControl = {
    signal, batchSize: 128,
    progress: update => { guard(); progress?.(update); guard(); },
  };
  const snapshot = await parseIfc4x3Step(source, control);
  guard();
  const result = await IfcGeometryGraph.capture(snapshot, control);
  guard();
  const graph = result.artifact;`,
 `/** 🧰 Retains one source snapshot and its certificates for the life of this preview. */
export async function prepareIfcAuthoredSolidWorld(source: string, options: Options, limits: IfcIoControl = {}) {
 const { signal, current, progress } = options;
 const guard = () => { signal.throwIfAborted(); current(); };
 guard();
 if (source.length > 250000 || new TextEncoder().encode(source).length > 250000) throw Error("ifc.brep.cap-input");
 const control: IfcIoControl = {
  ...limits, signal, batchSize: Math.min(limits.batchSize??128,128),
  progress: update => { guard(); progress?.(update); guard(); },
 };
 const snapshot = await parseIfc4x3Step(source, control);
 guard();
 let captured: ReturnType<typeof IfcGeometryGraph.capture> | undefined;
 const proofs = new Map<bigint,ReturnType<typeof certifyIfcPreviewSolid>>();
 const matches = (current:IfcSnapshot) => runIfcEditAsync(equalIfcValueSteps(current,snapshot),
  {signal,onProgress:control.progress,yieldEvery:256});
 async function project(productId:bigint){
  guard();
  if(productId<=0n)throw Error("ifc.brep.cap-input");
  captured ??= IfcGeometryGraph.capture(snapshot, control);
  const result=await captured;
  guard();
  const graph=result.artifact;`);
 source=once(source,"  const localMesh=await certifyIfcPreviewSolid(source,item.id,control);guard();",
  "  let proof=proofs.get(item.id);\n  if(!proof){proof=certifyIfcPreviewSolid(source,item.id,control);proofs.set(item.id,proof);}\n  const localMesh=await proof;guard();");
 assert.ok(source.trimEnd().endsWith("  });\n}"));
 source=source.trimEnd().slice(0,-1)+` }
 return {matches,project};
}

/** 🧭 Projects one complete certified native solid into its authored world coordinates. */
export async function readIfcAuthoredSolidWorld(source:string,productId:bigint,options:Options){
 options.signal.throwIfAborted();
 if(productId<=0n){options.current();throw Error("ifc.brep.cap-input");}
 return (await prepareIfcAuthoredSolidWorld(source,options)).project(productId);
}
`;
 updates.set(world,source);
 let route=updates.get(placed)!;
 route=once(route,'import {equalIfcValueSteps,runIfcEditAsync} from "../../🧬️schema/🔺️diff/🟦️.ts";\n',"");
 route=once(route,'import {parseIfc4x3Step,type IfcIoControl} from "../step.ts";','import type {IfcIoControl} from "../step.ts";');
 route=once(route,'import {readIfcAuthoredSolidWorld} from "./authored-solid-world.ts";','import {prepareIfcAuthoredSolidWorld} from "./authored-solid-world.ts";');
 route=once(route,`  const lexical=await parseIfc4x3Step(text,control);
  if(!await runIfcEditAsync(equalIfcValueSteps(snapshot,lexical),{signal:control.signal,onProgress:control.progress,yieldEvery:256}))return geometry;`,`
  const sourceProof=await prepareIfcAuthoredSolidWorld(text,
   {signal:control.signal,current:()=>control.signal.throwIfAborted(),progress:control.progress},control);
  if(!await sourceProof.matches(snapshot))return geometry;`);
 route=once(route,`    const proof=await readIfcAuthoredSolidWorld(text,product,{signal:control.signal,current:()=>control.signal.throwIfAborted(),progress:control.progress});`,
  "    const proof=await sourceProof.project(product);");
 updates.set(placed,route);
 const plan=Array.from(updates,([file,after])=>{
  const before=readR372Ordinary(file);
  assert.ok(Buffer.byteLength(file)<=256,file);
  return {file:relative(process.cwd(),file),before:before===undefined?null:hash(before),after:hash(after),bytes:Buffer.byteLength(after)};
 }).filter(row=>row.before!==row.after);
 return {updates,plan};
}

if(import.meta.main){
 const {updates,plan}=await batchedSolidPreview();
 await standaloneReleaseCommand({
  app:appPath,html:resolve(directory,"index.html"),build:resolve(directory,"build.ts"),scope:"ifc-standalone-batched-solid-preview",
  updates,plan,planFile:"ifc-standalone-r387-plan.json",
 });
}
