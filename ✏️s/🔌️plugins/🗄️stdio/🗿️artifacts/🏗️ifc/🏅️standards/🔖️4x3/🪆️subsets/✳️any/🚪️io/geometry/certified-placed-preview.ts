import type {IfcSnapshot} from "../../🧬️schema/📸️snapshot/🟦️.ts";
import {hasIfcSolidSourceSize,IFC_SOLID_SOURCE_MAX_ENTITIES} from "../solid-source-limits.ts";
import {ifcText,type IfcExchangeDiagnostic,type IfcTriangleMesh,type extractIfc4x3Triangles} from "../geometry.ts";
import type {IfcIoControl} from "../step.ts";
import {prepareIfcAuthoredSolidWorld} from "./authored-solid-world.ts";
import {certifiedMeshValues} from "./certified-solid-appearance.ts";

type Source = {read():Promise<string|undefined>;changedRecords?:ReadonlySet<bigint>};
type Control = IfcIoControl&{signal:AbortSignal};

/** 🪢 Adds only complete native shells from a matching source revision. */
export async function addProvedAdvancedSolids(snapshot:IfcSnapshot,geometry:Awaited<ReturnType<typeof extractIfc4x3Triangles>>,control:Control,source?:Source) {
  control.signal.throwIfAborted();
  if(!source||snapshot.entities.length>IFC_SOLID_SOURCE_MAX_ENTITIES)return geometry;
  const missing=geometry.diagnostics.filter(finding=>finding.code==="geometry.unsupported-item"&&(finding.message==="IFCADVANCEDBREP requires an explicit evaluator"||finding.message==="IFCADVANCEDBREPWITHVOIDS requires an explicit evaluator")&&finding.entityIds.length===2);
  if(!missing.length||missing.length>8)return geometry;
  const text=await source.read();
  if(!text||!hasIfcSolidSourceSize(text))return geometry;

  const sourceProof=await prepareIfcAuthoredSolidWorld(text,
   {signal:control.signal,current:()=>control.signal.throwIfAborted(),progress:control.progress},control);
  if(!await sourceProof.matches(snapshot))return geometry;
  const meshes=[...(geometry.artifact??[])],already=new Set(meshes.map(mesh=>mesh.productId)),resolved=new Set<IfcExchangeDiagnostic>();
 const bodies=new Map<bigint,IfcExchangeDiagnostic[]>();
 for(const finding of missing){
  const [product]=finding.entityIds;
  if(product===undefined||already.has(product))continue;
  const rows=bodies.get(product)??[];
  rows.push(finding);bodies.set(product,rows);
 }
 let remaining=(control.maxValues??10_000_000)-meshes.reduce((sum,mesh)=>sum+certifiedMeshValues(mesh),0);
 for(const [product,findings] of bodies){
  const name=snapshot.entities.find(entity=>entity.id===product);
  if(!name||new Set(findings.map(row=>row.entityIds[1])).size!==findings.length)continue;
  const previews:{mesh:IfcTriangleMesh;representationItem:bigint}[]=[];
  let values=0;
  try{
   for(const finding of findings){
    const item=finding.entityIds[1]!;
    const proof=await sourceProof.project(product,item);
    if(proof.product!==product||proof.item!==item||proof.bodyItems!==findings.length)break;
    const mesh:IfcTriangleMesh={entityId:item,productId:product,name:ifcText(name.args[2]),positions:proof.positions.map(point=>[...point]),indices:proof.triangles.flat(),
     ...(proof.rgba?{rgba:proof.rgba}:{}),...(proof.faceRgba?{faceRgba:proof.faceRgba}:{})};
    values+=certifiedMeshValues(mesh);
    if(values>remaining)break;
    previews.push({mesh,representationItem:proof.representationItem});
   }
  }catch(error){control.signal.throwIfAborted();if(!(error instanceof Error)||!error.message.startsWith("ifc.brep."))throw error;}
  if(previews.length!==findings.length)continue;
  remaining-=values;
  for(const finding of findings)resolved.add(finding);
  for(const {mesh,representationItem} of previews){
   meshes.push(mesh);
   if(mesh.rgba||mesh.faceRgba)for(const issue of geometry.diagnostics){
    if(issue.code==="geometry.style-unsupported"&&issue.entityIds.length===2&&issue.entityIds[0]===product&&issue.entityIds[1]===representationItem)resolved.add(issue);
   }
  }
 }
  return resolved.size?{...geometry,artifact:meshes,diagnostics:geometry.diagnostics.filter(finding=>!resolved.has(finding))}:geometry;
 }
