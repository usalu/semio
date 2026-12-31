/** 📦 Requires a defended column edit scope before enabling native depth publication. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {app,prototype} from "./ifc4-rail-depth-client-candidate.ts";
import {ownerPath,workerPath} from "./ifc4-column-qto-custody-overlay.ts";

const edition=resolve(prototype,"edition.ts");
const once=(source:string,before:string,after:string)=>{
  assert.equal(source.split(before).length,2,before);
  return source.replace(before,()=>after);
};
export function columnQtoUiUpdates(base:ReadonlyMap<string,string>):Map<string,string>{
  const updates=new Map(base),read=(path:string)=>updates.get(path)??readFileSync(path,"utf8");
  let owner=read(ownerPath);
  owner=once(owner," async inspectColumnDepth(",
    ' columnDepthSimple(product:bigint):boolean{return !this.#columnNativeRisks.has(product);}\n async inspectColumnDepth(');
  owner=once(owner,'  return {revision,product:proof.product,solid:proof.solid,representation:proof.representation,value,unit:proof.unit};',
    "  let editScope:\"depth\"|\"quantities\"|\"read-only\"=\"depth\";\n  try{\n   if(this.#columnQtoRequired(snapshot,product)){\n    await this.#columnQtoDraft(revision,product,value,control);\n    editScope=\"quantities\";\n   }\n  }catch(error){\n   if(!(error instanceof Error)||![\"ifc.column-qto.unsupported\",\"ifc.column-qto.conflict\",\"ifc.depth.capacity\"].includes(error.message))throw error;\n   editScope=\"read-only\";\n  }\n  this.#check(revision);\n  if(snapshot!==this.#snapshot||source!==this.#source)throw Error(\"ifc.depth.stale\");\n  return {revision,product:proof.product,solid:proof.solid,representation:proof.representation,value,unit:proof.unit,editScope};");
  updates.set(ownerPath,owner);

  let worker=read(workerPath);
  worker=once(worker,'value:string;unit:DepthLengthUnit}>;',
    'value:string;unit:DepthLengthUnit;editScope:"depth"|"quantities"|"read-only"}>;');
  worker=once(worker,'id: entity.id, globalId, typeName: entity.name, materialType:',
    'id: entity.id, globalId, typeName: entity.name, columnDepthSimple:entity.name==="IFCCOLUMN"&&owner.columnDepthSimple?.(entity.id)===true, materialType:');
  updates.set(workerPath,worker);

  let session=read(edition);
  session=once(session,'descriptionOptional: boolean; objectType?: string;',
    'descriptionOptional: boolean; columnDepthSimple?: boolean; objectType?: string;');
  session=once(session,'{kind:"column-depth-inspection";revision:string;product:bigint;requestId:string;solid:bigint;representation:bigint;value:string;unit:DepthLengthUnit}',
    '{kind:"column-depth-inspection";revision:string;product:bigint;requestId:string;solid:bigint;representation:bigint;value:string;unit:DepthLengthUnit;editScope:"depth"|"quantities"|"read-only"}');
  const start=session.indexOf("  inspectColumnDepthAtRevision("),end=session.indexOf("  inspectWallDepthAtRevision(",start);
  assert.ok(start>=0&&end>start);
  const scope=once(session.slice(start,end),'if(!unit)throw Error("ifc.depth.unit");return {...response,unit}',
    'if(!unit)throw Error("ifc.depth.unit");if(response.editScope!=="depth"&&response.editScope!=="quantities"&&response.editScope!=="read-only")throw Error("ifc.depth.scope");return {...response,unit}');
  session=session.slice(0,start)+scope+session.slice(end);
  updates.set(edition,session);

  let view=read(app);
  view=once(view,'typeProduct: boolean; materialType?: boolean; materialOccurrence?: boolean };',
    'typeProduct: boolean; materialType?: boolean; materialOccurrence?: boolean; columnDepthSimple?: boolean };');
  view=once(view,'typeProduct: false, materialType: row.materialType === true,',
    'typeProduct: false, columnDepthSimple:row.columnDepthSimple===true, materialType: row.materialType === true,');
  view=once(view,'const columnDepthUnits = new WeakMap<Model,{product:string;revision:string;unit:DepthLengthUnit}>();',
    'const columnDepthUnits = new WeakMap<Model,{product:string;revision:string;unit:DepthLengthUnit;editScope:"depth"|"quantities"|"read-only"}>();');
  view=once(view,'columnDepthUnits.set(current,{product:id,revision:result.revision,unit:result.unit})',
    'columnDepthUnits.set(current,{product:id,revision:result.revision,unit:result.unit,editScope:result.editScope})');
  view=once(view,'const inspectedColumnUnit=reviewedColumn&&reviewedColumn.product===committedEntity&&source?.edition==="IFC4"&&reviewedColumn.revision===source.session.revision?reviewedColumn.unit:undefined;',
    'const confirmedColumn=reviewedColumn&&reviewedColumn.product===committedEntity&&source?.edition==="IFC4"&&reviewedColumn.revision===source.session.revision?reviewedColumn:undefined;\nconst inspectedColumnUnit=confirmedColumn?.unit;');
  view=once(view,'const columnUnitReady=inspectedColumnUnit!==undefined||columnSiScale!==undefined;',
    'const columnUnitReady=confirmedColumn?confirmedColumn.editScope!=="read-only":columnSiScale!==undefined&&selected?.columnDepthSimple===true;\nconst columnQuantities=confirmedColumn?.editScope==="quantities";');
  view=once(view,'columnUnitNote.textContent=locale==="de"?"Lesen Sie die Tiefe ab, um die Projekteinheit zu prüfen.":"Read depth to verify the project unit.";',
    'columnUnitNote.textContent=confirmedColumn?.editScope==="read-only"?(locale==="de"?"Die Tiefe kann abgelesen werden. Zugehörige Mengen und Eigenschaften erlauben hier keine sichere Änderung.":"The depth can be read. Attached quantities and properties prevent a safe edit."):(locale==="de"?"Lesen Sie die Tiefe ab, um die Projekteinheit und Bearbeitbarkeit zu prüfen.":"Read depth to verify the project unit and edit scope.");\nif(columnQuantities){depthQuantityNote.hidden=false;depthQuantityNote.textContent=locale==="de"?"Die Änderung aktualisiert auch die Länge sowie das Brutto- und Nettovolumen.":"Applying depth also updates Length, GrossVolume, and NetVolume.";}');
  updates.set(app,view);
  return updates;
}
