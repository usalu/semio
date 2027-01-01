/** 🧱 Adds complete authored solids through the existing IFC type-map projection. */
import {hasIfcSolidSourceSize,IFC_SOLID_SOURCE_MAX_ENTITIES} from "../solid-source-limits.ts";
import type {IfcSnapshot} from "../../🧬️schema/📸️snapshot/🟦️.ts";
import {equalIfcValueSteps,runIfcEditAsync} from "../../🧬️schema/🔺️diff/🟦️.ts";
import {IfcGeometryGraph,ifcTransform,type IfcExchangeOutcome} from "../geometry.ts";
import {ifcMatrixOrientation} from "../orientation.ts";
import {resolveIfc4x3TypeRepresentations,type IfcTypePreviewMesh} from "../type-preview.ts";
import {ifcCheckpoint,type IfcIoControl} from "../step.ts";
import {IfcExactSolidInput} from "./ifc-exact-solid-input.ts";
import {createIfcPreviewSolidCertifier} from "./closed-solid-preview.ts";
import {certifiedMeshValues,certifiedSolidAppearance} from "./certified-solid-appearance.ts";

type Preview=IfcExchangeOutcome<IfcTypePreviewMesh[]>;

/** 🔎 Admits a mesh only for the current snapshot and an unambiguous resolved representation leaf. */
export async function addCertifiedIfcTypeSolids(snapshot:IfcSnapshot,typeId:bigint,readSource:string|undefined|(()=>Promise<string|undefined>),baseline:Preview,control:IfcIoControl={}):Promise<Preview>{
 control.signal?.throwIfAborted();
 if(!readSource||snapshot.entities.length>IFC_SOLID_SOURCE_MAX_ENTITIES)return baseline;
 const unsupported=baseline.diagnostics.filter(finding=>finding.code==="geometry.type-unsupported-item"&&finding.entityIds.length===3&&finding.entityIds[0]===typeId);
 if(!unsupported.length||unsupported.length>8)return baseline;
 const itemIds=new Set(unsupported.map(finding=>finding.entityIds[2]!)),solidIds=new Set<bigint>();
 for(let i=0;i<snapshot.entities.length&&itemIds.size;i++){
  if(i%256===0)await ifcCheckpoint(control,"type-solid-source-demand",i,snapshot.entities.length);
  const item=snapshot.entities[i]!;
  if(itemIds.delete(item.id)&&(item.name==="IFCADVANCEDBREP"||item.name==="IFCADVANCEDBREPWITHVOIDS"))solidIds.add(item.id);
 }
 if(!solidIds.size)return baseline;
 const eligible=unsupported.filter(finding=>solidIds.has(finding.entityIds[2]!));
 const source=typeof readSource==="function"?await readSource():readSource;
 control.signal?.throwIfAborted();
 if(!source||!hasIfcSolidSourceSize(source))return baseline;
 const exact=new IfcExactSolidInput(source,control);
 const parsed=await IfcExactSolidInput.topology(exact,source,control);
 if(!await runIfcEditAsync(equalIfcValueSteps(snapshot,parsed),{signal:control.signal,onProgress:control.progress,yieldEvery:256}))return baseline;
 const {artifact:graph}=await IfcGeometryGraph.capture(snapshot,control);
 if(!graph)return baseline;
 const type=graph.lookup(typeId),scale=await graph.lengthScaleAsync(control);
 if(!type||!Number.isFinite(scale)||!(scale>0))return baseline;
 const {artifact:leaves}=await resolveIfc4x3TypeRepresentations(snapshot,typeId,control);
 if(!leaves||leaves.length>64)return baseline;
 const meshes=[...(baseline.artifact??[])],resolved=new Set<typeof eligible[number]>();
 const styleDiagnostics:Preview["diagnostics"]=[];
 let remaining=(control.maxValues??10_000_000)-meshes.reduce((sum,mesh)=>sum+certifiedMeshValues(mesh),0);
 const certify=createIfcPreviewSolidCertifier(source,control,exact);
 for(const finding of eligible){
  const [,map,item]=finding.entityIds;
  const matching=leaves.filter(row=>row.mapId===map&&row.entityId===item);
  if(map===undefined||item===undefined||matching.length!==1||(matching[0]!.entityType!=="IFCADVANCEDBREP"&&matching[0]!.entityType!=="IFCADVANCEDBREPWITHVOIDS")||
     meshes.some(mesh=>mesh.mapId===map&&mesh.entityId===item))continue;
  const leaf=matching[0]!,orientation=ifcMatrixOrientation(leaf.frame);
  if(!orientation)continue;
  try{
   const proof=await certify(item);
   const positions=proof.vertices.map(vertex=>ifcTransform(leaf.frame,vertex).map(value=>value*scale) as [number,number,number]);
   if(positions.some(point=>point.some(value=>!Number.isFinite(value)))||
      new Set(positions.map(point=>point.join(","))).size!==positions.length)continue;
   const indices=proof.triangles.flatMap(([a,b,c])=>orientation<0?[a,c,b]:[a,b,c]);

   const entry=graph.lookup(leaf.representationId),items=entry?.args[3];
   const directlyRepresented=items?.kind==="aggregate"&&items.value.length===1&&items.value[0]?.kind==="reference"&&items.value[0].value===item;
   const appearance=certifiedSolidAppearance(graph,item,proof,[typeId,map,leaf.representationId],directlyRepresented);
   const mesh={entityId:item,typeId,mapId:map,mappingOrigin:leaf.mappingOrigin,name:type.name,positions,indices,...appearance};
   if(!appearance){
    styleDiagnostics.push({code:"geometry.type-style-unsupported",severity:"warning",
     message:"The certified shell uses a neutral appearance because its authored style is ambiguous or unsupported.",entityIds:[typeId,map,item]});
   }
   const size=certifiedMeshValues(mesh);
   if(size>remaining)continue;
   remaining-=size;
   meshes.push(mesh);resolved.add(finding);
  }catch(error){
   control.signal?.throwIfAborted();
   if(!(error instanceof Error)||!error.message.startsWith("ifc.brep.closed-solid.")&&!error.message.startsWith("ifc.brep.planar-convex."))throw error;
  }
 }
 return resolved.size?{artifact:meshes,fidelity:"partial",diagnostics:[...baseline.diagnostics.filter(finding=>!resolved.has(finding)),...styleDiagnostics]}:baseline;
}
