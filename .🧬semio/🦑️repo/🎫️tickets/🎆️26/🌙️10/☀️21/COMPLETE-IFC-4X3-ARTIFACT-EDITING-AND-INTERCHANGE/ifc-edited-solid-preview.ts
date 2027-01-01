/** 🛠️ Keeps a certified IFC preview synchronized to verified edited STEP bytes. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {styledSolidPreview} from "./ifc-styled-solid-preview.ts";
import {readR372Ordinary} from "./ifc-r372-source-cut.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=dirname(appPath),previewPath=resolve(directory,"../🚪️io/geometry/certified-placed-preview.ts");
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
const imports=`import type {IfcSnapshot} from "../../🧬️schema/📸️snapshot/🟦️.ts";
import {equalIfcValueSteps,runIfcEditAsync} from "../../🧬️schema/🔺️diff/🟦️.ts";
import {ifcText,type IfcExchangeDiagnostic,type extractIfc4x3Triangles} from "../geometry.ts";
import {parseIfc4x3Step,type IfcIoControl} from "../step.ts";
import {readIfcAuthoredSolidWorld} from "./authored-solid-world.ts";

type Source = {read():Promise<string|undefined>;changedRecords?:ReadonlySet<bigint>};
type Control = IfcIoControl&{signal:AbortSignal};

`;

/** 🧾 Keeps current-source equality as the admission boundary for edited and unedited IFC. */
export async function editedSolidPreview(){
 const {updates}=await styledSolidPreview();
 let app=updates.get(appPath)!;
 const before="async function addProvedAdvancedSolids(";
 const start=app.indexOf(before),end=app.indexOf("async function finishPlacedPreview(",start);
 assert.ok(start>=0&&end>start&&app.split(before).length===2);
 let implementation=app.slice(start,end).trim().replace(
  'async function addProvedAdvancedSolids(snapshot:IfcSnapshot,geometry:Awaited<ReturnType<typeof extractIfc4x3Triangles>>,control:OperationControl,source?:TexturePreviewSource)',
  'export async function addProvedAdvancedSolids(snapshot:IfcSnapshot,geometry:Awaited<ReturnType<typeof extractIfc4x3Triangles>>,control:Control,source?:Source)',
 );
 const replace=(old:string,next:string)=>{
  assert.equal(implementation.split(old).length,2,old);
  implementation=implementation.replace(old,()=>next);
 };
 replace("if(!source||source.changedRecords?.size)return geometry;","control.signal.throwIfAborted();\n  if(!source)return geometry;");
 replace("if(!text||text.length>250000)return geometry;","if(!text||text.length>250000||new TextEncoder().encode(text).length>250000)return geometry;");
 replace("editControl(control)","{signal:control.signal,onProgress:control.progress,yieldEvery:256}");
 replace("name:name.name","name:ifcText(name.args[2])");
 updates.set(previewPath,imports+"/** 🪢 Adds only complete native shells from a matching source revision. */\n"+implementation+"\n");
 const old='import { readIfcAuthoredSolidWorld }';
 const lines=app.split("\n");
 const candidate=lines.findIndex(line=>line.includes("import {readIfcAuthoredSolidWorld}")||line.includes(old));
 assert.ok(candidate>=0);
 const original=lines[candidate]!;
 app=app.slice(0,start)+app.slice(end);
 app=app.replace(original,'import {addProvedAdvancedSolids} from "../🚪️io/geometry/certified-placed-preview.ts";');
 updates.set(appPath,app);
 const plan=Array.from(updates,([file,after])=>{
  const before=readR372Ordinary(file);
  assert.ok(Buffer.byteLength(file)<=256,file);
  return {file:relative(process.cwd(),file),before:before===undefined?null:hash(before),after:hash(after),bytes:Buffer.byteLength(after)};
 }).filter(row=>row.before!==row.after);
 return {updates,plan};
}

if(import.meta.main){
 const {updates,plan}=await editedSolidPreview();
 await standaloneReleaseCommand({
  app:appPath,html:resolve(directory,"index.html"),build:resolve(directory,"build.ts"),scope:"ifc-standalone-edited-solid-preview",
  updates,plan,planFile:"ifc-standalone-r383-plan.json",
 });
}
