/** 🧱 Adds complete authored solids through the existing IFC type-map projection. */
import type {IfcSnapshot} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";
import {equalIfcValueSteps,runIfcEditAsync} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/🔺️diff/🟦️.ts";
import {IfcGeometryGraph,ifcTransform,type IfcExchangeOutcome} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry.ts";
import {ifcMatrixOrientation} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/orientation.ts";
import {resolveIfc4x3TypeRepresentations,type IfcTypePreviewMesh} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/type-preview.ts";
import {parseIfc4x3Step,type IfcIoControl} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import {certifyIfcAuthoredClosedSolid} from "./ifc-authored-closed-solid.ts";

type Preview=IfcExchangeOutcome<IfcTypePreviewMesh[]>;
const values=(mesh:IfcTypePreviewMesh)=>mesh.positions.length*3+mesh.indices.length+(mesh.normals?.length??0)*3+(mesh.normalIndices?.length??0);

/** 🔎 Admits a mesh only for the current snapshot and an unambiguous resolved representation leaf. */
export async function addCertifiedIfcTypeSolids(snapshot:IfcSnapshot,typeId:bigint,source:string|undefined,baseline:Preview,control:IfcIoControl={}):Promise<Preview>{
 control.signal?.throwIfAborted();
 if(!source||source.length>250000||new TextEncoder().encode(source).length>250000)return baseline;
 const eligible=baseline.diagnostics.filter(finding=>finding.code==="geometry.type-unsupported-item"&&finding.entityIds.length===3&&finding.entityIds[0]===typeId);
 if(!eligible.length||eligible.length>8||snapshot.entities.length>4096)return baseline;
 const parsed=await parseIfc4x3Step(source,control);
 if(!await runIfcEditAsync(equalIfcValueSteps(snapshot,parsed),{signal:control.signal,onProgress:control.progress,yieldEvery:256}))return baseline;
 const {artifact:graph}=await IfcGeometryGraph.capture(snapshot,control);
 if(!graph)return baseline;
 const type=graph.lookup(typeId),scale=await graph.lengthScaleAsync(control);
 if(!type||!Number.isFinite(scale)||!(scale>0))return baseline;
 const {artifact:leaves}=await resolveIfc4x3TypeRepresentations(snapshot,typeId,control);
 if(!leaves||leaves.length>64)return baseline;
 const meshes=[...(baseline.artifact??[])],resolved=new Set<typeof eligible[number]>();
 let remaining=(control.maxValues??10_000_000)-meshes.reduce((sum,mesh)=>sum+values(mesh),0);
 for(const finding of eligible){
  const [,map,item]=finding.entityIds;
  const matching=leaves.filter(row=>row.mapId===map&&row.entityId===item);
  if(map===undefined||item===undefined||matching.length!==1||matching[0]!.entityType!=="IFCADVANCEDBREP"||
     meshes.some(mesh=>mesh.mapId===map&&mesh.entityId===item))continue;
  const leaf=matching[0]!,orientation=ifcMatrixOrientation(leaf.frame);
  if(!orientation)continue;
  try{
   const proof=await certifyIfcAuthoredClosedSolid(source,item,control);
   const positions=proof.vertices.map(vertex=>ifcTransform(leaf.frame,vertex).map(value=>value*scale) as [number,number,number]);
   if(positions.some(point=>point.some(value=>!Number.isFinite(value)))||
      new Set(positions.map(point=>point.join(","))).size!==positions.length)continue;
   const indices=proof.triangles.flatMap(([a,b,c])=>orientation<0?[a,c,b]:[a,b,c]);
   const mesh={entityId:item,typeId,mapId:map,mappingOrigin:leaf.mappingOrigin,name:type.name,positions,indices};
   const size=values(mesh);
   if(size>remaining)continue;
   remaining-=size;
   meshes.push(mesh);resolved.add(finding);
  }catch(error){
   control.signal?.throwIfAborted();
   if(!(error instanceof Error)||!error.message.startsWith("ifc.brep.closed-solid."))throw error;
  }
 }
 return resolved.size?{artifact:meshes,fidelity:"partial",diagnostics:baseline.diagnostics.filter(finding=>!resolved.has(finding))}:baseline;
}
