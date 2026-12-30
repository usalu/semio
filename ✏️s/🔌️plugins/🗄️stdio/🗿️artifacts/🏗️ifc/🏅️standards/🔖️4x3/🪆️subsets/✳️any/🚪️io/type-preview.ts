/** 🧱️ Explicit geometry-only type representation preview in represented local coordinates. */
import type {IfcSnapshot} from "../🧬️schema/📸️snapshot/🟦️.ts";
import {ifcIsSubtype} from "../🧬️schema/📚️catalog/🟦️.ts";
import {IfcGeometryGraph,ifcAggregate,ifcIdentity,type IfcExchangeOutcome,type IfcTriangleMesh,type IfcMatrix} from "./geometry.ts";
import {captureIfcGeometryControl,type IfcGeometryControl} from "./geometry/control.ts";
import {captureIfcIoControlScope,runIfcIoSteps} from "./control.ts";
import {IfcStepError} from "./step.ts";
import {ifcGeometryEntity,ifcGeometryFieldSteps} from "./geometry/source.ts";
import {IfcRepresentationCursor} from "./geometry/mapping.ts";
import {IfcTriangulatedFaceWork} from "./geometry/triangulated.ts";
import {ifcPolygonalFaceSetSteps} from "./geometry/polygonal.ts";
export interface IfcTypePreviewMesh extends IfcTriangleMesh {typeId:bigint;mapId:bigint;mappingOrigin:IfcMatrix}
export interface IfcTypeRepresentationLeaf {typeId:bigint;mapId:bigint;representationId:bigint;entityId:bigint;entityType:string;mappingOrigin:IfcMatrix;frame:IfcMatrix}
/** 🔎️ Traverse actual type maps without synthesizing product occurrences or mutating the source. */
export async function resolveIfc4x3TypeRepresentations(snapshot:IfcSnapshot,typeId:bigint,control:IfcGeometryControl={}):Promise<IfcExchangeOutcome<IfcTypeRepresentationLeaf[]>> {
 const captured=captureIfcGeometryControl(control),scope=captureIfcIoControlScope(captured);control=scope.control;const admitted=await scope.run(()=>IfcGeometryGraph.capture(snapshot,control));if(!admitted.artifact)return{fidelity:admitted.fidelity,diagnostics:admitted.diagnostics};const graph=admitted.artifact,leaves:IfcTypeRepresentationLeaf[]=[];
 try{const type=graph.lookup(typeId);if(!type||!ifcIsSubtype(type.name,"IFCTYPEPRODUCT"))throw new IfcStepError("geometry.type","A declared IFC type product is required");const value=await runIfcIoSteps(ifcGeometryFieldSteps(graph,type,"IFCTYPEPRODUCT","RepresentationMaps"),control,"type-maps");if(value.kind==="unset")return{artifact:[],fidelity:"unsupported",diagnostics:[{code:"geometry.type-no-maps",severity:"warning",message:"Type has no representation maps",entityIds:[typeId]}]};
  for(const entry of ifcAggregate(value)){const map=graph.ref(entry);ifcGeometryEntity(map,["IFCREPRESENTATIONMAP"]);const origin=graph.axis(map.args[0]),representation=graph.ref(map.args[1]);ifcGeometryEntity(representation,["IFCSHAPEREPRESENTATION"]);const cursor=new IfcRepresentationCursor(graph,ifcAggregate(representation.args[3]),ifcIdentity(),control.maxDepth!,control.maxValues!);for(;;){const leaf=await runIfcIoSteps(cursor.nextSteps(),control,"type-mappings");if(!leaf)break;leaves.push({typeId,mapId:map.id,representationId:representation.id,entityId:leaf.item.id,entityType:leaf.item.name,mappingOrigin:origin,frame:leaf.world});}}
  return{artifact:leaves,fidelity:"partial",diagnostics:[{code:"geometry.type-textures-omitted",severity:"warning",message:"Type map traversal does not render textures or geometry",entityIds:[typeId]}]};
 }catch(error){scope.rethrowCallerFailure();if(error instanceof IfcStepError&&error.code==="io.cancelled")throw error;return{fidelity:"unsupported",diagnostics:[{code:"geometry.type-preview",severity:"error",message:String(error),entityIds:[typeId]}]};}
}
/** 🧭️ Resolve type-map face sets in represented local coordinates. */
export async function previewIfc4x3Type(snapshot:IfcSnapshot,typeId:bigint,control:IfcGeometryControl={}):Promise<IfcExchangeOutcome<IfcTypePreviewMesh[]>> {
 const captured=captureIfcGeometryControl(control),scope=captureIfcIoControlScope(captured);control=scope.control;
 const admitted=await scope.run(()=>IfcGeometryGraph.capture(snapshot,control));if(!admitted.artifact)return{fidelity:admitted.fidelity,diagnostics:admitted.diagnostics};
 const graph=admitted.artifact,diagnostics:IfcExchangeOutcome<IfcTypePreviewMesh[]>["diagnostics"]=[],meshes:IfcTypePreviewMesh[]=[];let remaining=control.maxValues!;
 try {
  const type=graph.lookup(typeId);if(!type||!ifcIsSubtype(type.name,"IFCTYPEPRODUCT"))throw new IfcStepError("geometry.type","A declared IFC type product is required");
  const value=await runIfcIoSteps(ifcGeometryFieldSteps(graph,type,"IFCTYPEPRODUCT","RepresentationMaps"),control,"type-maps");
  if(value.kind==="unset")return{artifact:[],fidelity:"unsupported",diagnostics:[{code:"geometry.type-no-maps",severity:"warning",message:"Type has no representation maps",entityIds:[typeId]}]};
  const maps=ifcAggregate(value),scale=await graph.lengthScaleAsync(control);
  for(const entry of maps){const map=graph.ref(entry);ifcGeometryEntity(map,["IFCREPRESENTATIONMAP"]);const origin=graph.axis(map.args[0]),representation=graph.ref(map.args[1]);ifcGeometryEntity(representation,["IFCSHAPEREPRESENTATION"]);
   const cursor=new IfcRepresentationCursor(graph,ifcAggregate(representation.args[3]),ifcIdentity(),control.maxDepth!,control.maxValues!);
   for(;;){const leaf=await runIfcIoSteps(cursor.nextSteps(),control,"type-mappings");if(!leaf)break;const {item,world}=leaf;
    let mesh:Pick<IfcTriangleMesh,"positions"|"indices"|"normals"|"normalIndices">;
    if(item.name==="IFCPOLYGONALFACESET") {
     mesh=await runIfcIoSteps(ifcPolygonalFaceSetSteps(graph,item,world,scale,remaining),control,"type-polygonal");
    }else if(item.name==="IFCTRIANGULATEDFACESET") {
     const work=await runIfcIoSteps(IfcTriangulatedFaceWork.captureSteps(graph,item,world,scale,remaining),control,"type-triangulation");
     await runIfcIoSteps(work.verticesSteps(),control,"vertices");
     await runIfcIoSteps(work.normalsSteps(),control,"normals");
     await runIfcIoSteps(work.pnSteps(),control,"pn");
     await runIfcIoSteps(work.trianglesSteps(),control,"triangles");
     await runIfcIoSteps(work.previewValidationSteps(),control,"validation");
     mesh=work.mesh();
    }else {
     diagnostics.push({code:"geometry.type-unsupported-item",severity:"warning",message:"Type preview supports triangulated and polygonal face sets",entityIds:[typeId,map.id,item.id]});
     continue;
    }
    const size=mesh.positions.length*3+mesh.indices.length+(mesh.normals?.length??0)*3+(mesh.normalIndices?.length??0);if(size>remaining)throw new IfcStepError("geometry.limit","Type preview exceeds the geometry grant");remaining-=size;meshes.push({...mesh,entityId:item.id,typeId,mapId:map.id,mappingOrigin:origin,name:type.name});
   }
  }
  diagnostics.push({code:"geometry.type-textures-omitted",severity:"warning",message:"Type preview contains geometry only; materials, textures and closed-solid verification are omitted",entityIds:[typeId]});return{artifact:meshes,fidelity:meshes.length?"partial":"unsupported",diagnostics};
 }catch(error){scope.rethrowCallerFailure();if(error instanceof IfcStepError&&error.code==="io.cancelled")throw error;return{fidelity:"unsupported",diagnostics:[{code:"geometry.type-preview",severity:"error",message:String(error),entityIds:[typeId]}]};}
}
