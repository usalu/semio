/** 📦 Binds exact column length metadata through the native worker and the editor. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {dirname,relative,resolve} from "node:path";
import {app,prototype} from "./ifc4-rail-depth-client-candidate.ts";

const edition=resolve(prototype,"edition.ts"),worker=resolve(prototype,"edition-worker.ts");
export const unitPath=resolve(prototype,"../../../../..","🔎️details/✏️edit/depth-length-unit.ts");
function unitImport(file:string){
  const name=relative(dirname(file),unitPath).replaceAll("\\","/");
  return JSON.stringify(name.startsWith(".")?name:"./"+name);
}
function once(text:string,anchor:string,result:string){
  assert.equal(text.split(anchor).length,2,anchor);
  return text.replace(anchor,()=>result);
}

/** 🔐 Carries the validated unit variant without altering the earlier wall inspection schema. */
export function inchColumnTransportUpdates(base:ReadonlyMap<string,string>):Map<string,string>{
  const updates=new Map(base),read=(path:string)=>updates.get(path)??readFileSync(path,"utf8");
  let session='import {readDepthLengthUnit,type DepthLengthUnit} from '+unitImport(edition)+';\n'+read(edition);
  session=once(session,'{kind:"column-depth-inspection";revision:string;product:bigint;requestId:string;solid:bigint;representation:bigint;value:string;scale10:number}',
    '{kind:"column-depth-inspection";revision:string;product:bigint;requestId:string;solid:bigint;representation:bigint;value:string;unit:DepthLengthUnit}');
  const start=session.indexOf("  inspectColumnDepthAtRevision("),end=session.indexOf("  inspectWallDepthAtRevision(",start);
  assert.ok(start>0&&end>start);
  const old=session.slice(start,end);
  const next=once(old,'||!Number.isInteger(response.scale10)||response.scale10< -18||response.scale10>18)throw Error("ifc.depth.stale");return response',
    ')throw Error("ifc.depth.stale");const unit=readDepthLengthUnit(response.unit);if(!unit)throw Error("ifc.depth.unit");return {...response,unit}');
  updates.set(edition,session.slice(0,start)+next+session.slice(end));

  let workerSource='import type {DepthLengthUnit} from '+unitImport(worker)+';\n'+read(worker);
  workerSource=once(workerSource,'inspectColumnDepth?(revision:string,product:bigint,control:PropertyWorkControl):Promise<{revision:string;product:bigint;solid:bigint;representation:bigint;value:string;scale10:number}>;',
    'inspectColumnDepth?(revision:string,product:bigint,control:PropertyWorkControl):Promise<{revision:string;product:bigint;solid:bigint;representation:bigint;value:string;unit:DepthLengthUnit}>;');
  updates.set(worker,workerSource);

  let source='import {depthLengthSymbol,type DepthLengthUnit} from '+unitImport(app)+';\n'+read(app);
  source=once(source,'const wallDepthUnits = new WeakMap<Model,{product:string;scale10:number}>();',
    'const wallDepthUnits = new WeakMap<Model,{product:string;scale10:number}>();\nconst columnDepthUnits = new WeakMap<Model,{product:string;unit:DepthLengthUnit}>();');
  source=once(source,'const depthUnitSymbol=(scale:number)=>depthUnitSymbols[scale]??("10^"+scale+" m");',
    'const depthUnitSymbol=(scale:number)=>depthUnitSymbols[scale]??("10^"+scale+" m");\nconst depthSiScales=Object.keys(depthUnitSymbols).map(Number);');
  source=once(source,'const depthQuantityNote = document.createElement("p");',
    'const depthQuantityNote = document.createElement("p");\nconst columnUnitNote=document.createElement("p");columnUnitNote.id="ifc-column-unit-note";columnUnitNote.hidden=true;');
  source=once(source,'apply.after(depthInspect,depthInspection,depthLabel,depthInput,depthApply,depthQuantityNote);',
    'apply.after(depthInspect,depthInspection,depthLabel,depthInput,depthApply,depthQuantityNote,columnUnitNote);');
  source=once(source,'if(depthQuantityNote.hidden)depthInput.removeAttribute("aria-describedby");\nelse depthInput.setAttribute("aria-describedby",depthQuantityNote.id);',`
const columnScale=source?.edition==="IFC4"?source.metresPerUnit:undefined;
const columnSiScale=columnScale===undefined?undefined:depthSiScales.find(scale=>10**scale===columnScale);
const reviewedColumn=model&&columnDepthVisible?columnDepthUnits.get(model):undefined;
const inspectedColumnUnit=reviewedColumn?.product===committedEntity?reviewedColumn?.unit:undefined;
const columnUnitReady=inspectedColumnUnit!==undefined||columnSiScale!==undefined;
columnUnitNote.hidden=!columnDepthVisible||columnUnitReady;
columnUnitNote.textContent=locale==="de"?"Lesen Sie die Tiefe ab, um die Projekteinheit zu prüfen.":"Read depth to verify the project unit.";
if(!depthQuantityNote.hidden)depthInput.setAttribute("aria-describedby",depthQuantityNote.id);
else if(!columnUnitNote.hidden)depthInput.setAttribute("aria-describedby",columnUnitNote.id);
else depthInput.removeAttribute("aria-describedby");`);
  source=once(source,'&&(columnDepthVisible||wallDepthVisible&&wallReady)&&','&&(columnDepthVisible&&columnUnitReady||wallDepthVisible&&wallReady)&&');
  source=once(source,'const depthScale=source?.edition==="IFC4"?source.metresPerUnit:undefined,inspectedWallUnit=wallReady?reviewedWall?.scale10:undefined,depthUnit=inspectedWallUnit!==undefined?depthUnitSymbol(inspectedWallUnit):depthScale===1?"m":depthScale===0.001?"mm":depthScale===0.01?"cm":depthScale===0.1?"dm":depthScale===1000?"km":depthScale===undefined?(locale==="de"?"Projekteinheit":"project unit"):`${depthScale} m`;',
    'const inspectedWallUnit=wallReady?reviewedWall?.scale10:undefined,depthUnit=inspectedWallUnit!==undefined?depthUnitSymbol(inspectedWallUnit):inspectedColumnUnit?depthLengthSymbol(inspectedColumnUnit):columnSiScale!==undefined?depthUnitSymbol(columnSiScale):(locale==="de"?"Projekteinheit":"project unit");');
  source=once(source,'if(wall){wallDepthUnits.set(current,{product:id,scale10:result.scale10});updateControls();}const unit=depthUnitSymbol(result.scale10);',
    'let unit:string;if(result.kind==="wall-depth-inspection"){wallDepthUnits.set(current,{product:id,scale10:result.scale10});unit=depthUnitSymbol(result.scale10)}else{columnDepthUnits.set(current,{product:id,unit:result.unit});unit=depthLengthSymbol(result.unit)}updateControls();');
  updates.set(app,source);
  return updates;
}
