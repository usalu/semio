/** 📦 Composes the exact IFC4 inch and foot wall workflow with the current column release. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {relative,resolve} from "node:path";
import {app,prototype} from "./ifc4-rail-depth-client-candidate.ts";
import {updates as decimal} from "./ifc-standalone-r351-portable.ts";
import {ownerPath,wallImperialUpdates,wallPath} from "./ifc4-wall-imperial-overlay.ts";
import {wallTransportUpdates,workerPath} from "./ifc4-wall-unit-transport-overlay.ts";
import {wallPropertyUnitUpdates} from "./ifc4-wall-property-unit-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

function once(source:string,before:string,after:string):string{
  assert.equal(source.split(before).length,2,before);
  return source.replace(before,()=>after);
}
const wall=wallImperialUpdates();
const ordinaryOwner=readFileSync(ownerPath,"utf8");
const wallOwner=wall.get(ownerPath)!;
let owner=decimal.get(ownerPath)!;
for(const anchor of [" async inspectWallDepth(","id=railPlan.units"]){
  const start=ordinaryOwner.indexOf(anchor),wallStart=wallOwner.indexOf(anchor);
  assert.ok(start>=0&&wallStart>=0,anchor);
  const prior=ordinaryOwner.slice(ordinaryOwner.lastIndexOf("\n",start-1)+1,ordinaryOwner.indexOf("\n",start));
  const updated=wallOwner.slice(wallOwner.lastIndexOf("\n",wallStart-1)+1,wallOwner.indexOf("\n",wallStart));
  if(prior!==updated)owner=once(owner,prior,updated);
}
assert.ok(owner.includes("unit:p.lengthUnit")&&owner.includes("scale10===undefined){row.editable=false;continue}"));
const base=new Map(decimal);
base.set(wallPath,once(wall.get(wallPath)!,
  "let declared:any;for(const item of declaredUnits){const entry=entities.get(v.reference(item));",
  "let declared:(typeof rows)[number]|undefined;for(const item of declaredUnits){const id=v.reference(item),entry=id===undefined?undefined:entities.get(id);"));
base.set(ownerPath,owner);
export const updates=wallPropertyUnitUpdates(wallTransportUpdates(base));
updates.set(workerPath,once(updates.get(workerPath)!,
  'import {readDepthLengthUnit} from "../../../../../🔎️details/✏️edit/depth-length-unit.ts";\n',""));

let view=updates.get(app)!;
view=once(view,'const wallDepthUnits = new WeakMap<Model,{product:string;scale10:number}>();',
  'const wallDepthUnits = new WeakMap<Model,{product:string;unit:DepthLengthUnit}>();');
view=once(view,'columnUnitNote.hidden=!columnDepthVisible||columnUnitReady;',
  'columnUnitNote.hidden=!(columnDepthVisible&&!columnUnitReady||wallDepthVisible&&!wallReady);');
view=once(view,'const inspectedWallUnit=wallReady?reviewedWall?.scale10:undefined,depthUnit=inspectedWallUnit!==undefined?depthUnitSymbol(inspectedWallUnit):',
  'const inspectedWallUnit=wallReady?reviewedWall?.unit:undefined,depthUnit=inspectedWallUnit?depthLengthSymbol(inspectedWallUnit):');
view=once(view,'wallDepthUnits.set(current,{product:id,scale10:result.scale10});unit=depthUnitSymbol(result.scale10)',
  'wallDepthUnits.set(current,{product:id,unit:result.unit});unit=depthLengthSymbol(result.unit)');
updates.set(app,view);

const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
export const plan=[...updates].map(([file,text])=>({file:relative(process.cwd(),file),before:existsSync(file)?sha(readFileSync(file,"utf8")):null,after:sha(text),bytes:Buffer.byteLength(text)}));
if(import.meta.main)await standaloneReleaseCommand({
  app,html:resolve(prototype,"index.html"),build:resolve(prototype,"build.ts"),
  scope:"ifc-standalone-imperial-wall-depth",updates,plan,planFile:"ifc-standalone-r352-plan.json",
});
