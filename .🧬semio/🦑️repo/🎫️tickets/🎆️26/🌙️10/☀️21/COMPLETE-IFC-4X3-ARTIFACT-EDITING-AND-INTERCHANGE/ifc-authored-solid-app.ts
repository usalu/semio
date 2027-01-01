/** 📦 Publishes a fully proved native AdvancedBrep into the normal placed viewport. */
import assert from "node:assert/strict";
import {dirname,relative,resolve,sep} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {captureInstalledR372} from "./ifc-r372-installed.ts";
import {portableRepeatViewport} from "./ifc-r373-portable.ts";
import {authoredSolidWorldSource,solidWorldPath} from "./ifc-authored-solid-world-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=dirname(appPath);
const module=relative(directory,solidWorldPath).split(sep).join("/");
export function authoredSolidAppUpdates(installed:ReadonlyMap<string,string>,viewport=portableRepeatViewport(installed).updates){
 const updates=new Map(viewport);
 let app=updates.get(appPath)!;
 function replace(from:string,to:string){
  assert.equal(app.split(from).length,2,from);
  app=app.replace(from,()=>to);
 }
 app="import {readIfcAuthoredSolidWorld} from "+JSON.stringify(module)+";\n"+app;
 const before="async function finishPlacedPreview(snapshot:IfcSnapshot,geometry:";
 const addition=`
 async function addProvedAdvancedSolids(snapshot:IfcSnapshot,geometry:Awaited<ReturnType<typeof extractIfc4x3Triangles>>,control:OperationControl,source?:TexturePreviewSource) {
  if(!source||source.changedRecords?.size)return geometry;
  const missing=geometry.diagnostics.filter(finding=>finding.code==="geometry.unsupported-item"&&finding.message==="IFCADVANCEDBREP requires an explicit evaluator"&&finding.entityIds.length===2);
  if(!missing.length||missing.length>8)return geometry;
  const text=await source.read();
  if(!text||text.length>250000)return geometry;
  const lexical=await parseIfc4x3Step(text,control);
  if(!await runIfcEditAsync(equalIfcValueSteps(snapshot,lexical),editControl(control)))return geometry;
  const meshes=[...(geometry.artifact??[])],already=new Set(meshes.map(mesh=>mesh.productId)),resolved=new Set<IfcExchangeDiagnostic>();
  for(const finding of missing){
   const [product,item]=finding.entityIds;
   if(product===undefined||item===undefined||already.has(product))continue;
   const name=snapshot.entities.find(entity=>entity.id===product);
   if(!name)continue;
   try{
    const proof=await readIfcAuthoredSolidWorld(text,product,{signal:control.signal,current:()=>control.signal.throwIfAborted(),progress:control.progress});
    if(proof.product!==product||proof.item!==item)continue;
    meshes.push({entityId:item,productId:product,name:name.name,positions:proof.positions.map(point=>[...point]),indices:proof.triangles.flat()});
    resolved.add(finding);already.add(product);
   }catch(error){control.signal.throwIfAborted();if(!(error instanceof Error)||!error.message.startsWith("ifc.brep."))throw error;}
  }
  return resolved.size?{...geometry,artifact:meshes,diagnostics:geometry.diagnostics.filter(finding=>!resolved.has(finding))}:geometry;
 }
 `;
 replace(before,addition+before);
 replace("  const meshes = geometry.artifact ?? [];\n  const framing", "  geometry=await addProvedAdvancedSolids(snapshot,geometry,control,textureSource);\n  const meshes = geometry.artifact ?? [];\n  const framing");
 updates.set(appPath,app);
 updates.set(solidWorldPath,authoredSolidWorldSource());
 return updates;
}

if(import.meta.main){
 const updates=authoredSolidAppUpdates(captureInstalledR372().installed);
 await standaloneReleaseCommand({
 app:appPath,html:resolve(directory,"index.html"),build:resolve(directory,"build.ts"),scope:"ifc-standalone-authored-solid",
 updates,plan:[],planFile:"ifc-standalone-r376-plan.json",
});
}
