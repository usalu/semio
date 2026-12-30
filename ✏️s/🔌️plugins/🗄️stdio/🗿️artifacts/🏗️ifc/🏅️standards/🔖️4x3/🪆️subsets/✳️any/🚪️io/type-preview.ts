/** 🧱️ Explicit geometry-only type representation preview in represented local coordinates. */
import type {IfcSnapshot} from "../🧬️schema/📸️snapshot/🟦️.ts";
import {ifcIsSubtype} from "../🧬️schema/📚️catalog/🟦️.ts";
import {IfcGeometryGraph,ifcAggregate,ifcExtrudedAreaSteps,ifcIdentity,ifcPlaneAngleScale,type IfcExchangeOutcome,type IfcTriangleMesh,type IfcMatrix} from "./geometry.ts";
import {captureIfcGeometryControl,type IfcGeometryControl} from "./geometry/control.ts";
import {captureIfcIoControlScope,runIfcIoSteps} from "./control.ts";
import {IfcStepError} from "./step.ts";
import {ifcHorizontalSectionedSolidSteps} from "./geometry/sectioned-solid.ts";
import {ifcGeometryEntity,ifcGeometryFieldSteps} from "./geometry/source.ts";
import {IfcRepresentationCursor} from "./geometry/mapping.ts";
import {IfcTriangulatedFaceWork} from "./geometry/triangulated.ts";
import {ifcPolygonalFaceSetSteps} from "./geometry/polygonal.ts";
import {ifcFacetedBrepSteps} from "./geometry/faceted-brep.ts";
import {ifcCsgSolidSteps,ifcStraightSweptDiskSteps} from "./geometry/csg.ts";
import {ifcIndexedBentSweepSteps} from "./geometry/swept-indexed.ts";
import {ifcBooleanItem,IfcBooleanWork} from "./geometry/boolean.ts";
import {ifcMatrixOrientation} from "./orientation.ts";
import {ifcRevolvedAreaSteps} from "./geometry/revolve.ts";
function* reverseTypeWinding(mesh:Pick<IfcTriangleMesh,"indices">):Generator<void,void,void>{for(let at=0;at<mesh.indices.length;at+=3){yield;[mesh.indices[at+1],mesh.indices[at+2]]=[mesh.indices[at+2]!,mesh.indices[at+1]!];}}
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
/** 🧭️ Resolve supported type-map solids and face sets in represented local coordinates. */
export async function previewIfc4x3Type(snapshot:IfcSnapshot,typeId:bigint,control:IfcGeometryControl={}):Promise<IfcExchangeOutcome<IfcTypePreviewMesh[]>> {
 const captured=captureIfcGeometryControl(control),scope=captureIfcIoControlScope(captured);control=scope.control;
 const admitted=await scope.run(()=>IfcGeometryGraph.capture(snapshot,control));if(!admitted.artifact)return{fidelity:admitted.fidelity,diagnostics:admitted.diagnostics};
 const graph=admitted.artifact,diagnostics:IfcExchangeOutcome<IfcTypePreviewMesh[]>["diagnostics"]=[],meshes:IfcTypePreviewMesh[]=[];let remaining=control.maxValues!,angleScale:number|undefined,booleanWork:IfcBooleanWork|undefined,validEmpty=false;const visitedItems=new Set<bigint>();
 try {
  const type=graph.lookup(typeId);if(!type||!ifcIsSubtype(type.name,"IFCTYPEPRODUCT"))throw new IfcStepError("geometry.type","A declared IFC type product is required");
  const value=await runIfcIoSteps(ifcGeometryFieldSteps(graph,type,"IFCTYPEPRODUCT","RepresentationMaps"),control,"type-maps");
  if(value.kind==="unset")return{artifact:[],fidelity:"unsupported",diagnostics:[{code:"geometry.type-no-maps",severity:"warning",message:"Type has no representation maps",entityIds:[typeId]}]};
  const maps=ifcAggregate(value),scale=await graph.lengthScaleAsync(control);
  for(const entry of maps){const map=graph.ref(entry);ifcGeometryEntity(map,["IFCREPRESENTATIONMAP"]);const origin=graph.axis(map.args[0]),representation=graph.ref(map.args[1]);ifcGeometryEntity(representation,["IFCSHAPEREPRESENTATION"]);
   const cursor=new IfcRepresentationCursor(graph,ifcAggregate(representation.args[3]),ifcIdentity(),control.maxDepth!,control.maxValues!);
   for(;;){const leaf=await runIfcIoSteps(cursor.nextSteps(),control,"type-mappings");if(!leaf)break;const {item,world}=leaf;
    let mesh:Pick<IfcTriangleMesh,"positions"|"indices"|"normals"|"normalIndices">;
    if(item.name==="IFCBOOLEANCLIPPINGRESULT"||(item.name==="IFCCSGSOLID"&&graph.ref(item.args[0]).name==="IFCBOOLEANCLIPPINGRESULT")) {
     diagnostics.push({code:"geometry.type-unsupported-item",severity:"warning",message:"Boolean clipping results are not supported in type preview",entityIds:[typeId,map.id,item.id]});continue;
    }else if(ifcBooleanItem(graph,item)) {
     booleanWork??=new IfcBooleanWork(control,captured.booleanEvaluation,captured.curveSampling);
     const result=await booleanWork.evaluate(graph,item,world,scale,remaining,visitedItems);
     if(result.kind==="empty"){validEmpty=true;diagnostics.push({code:"geometry.type-empty-boolean",severity:"warning",message:"The regularized Boolean expression is explicitly empty",entityIds:[typeId,map.id,item.id]});continue;}
     mesh=result.mesh;
    }else if(item.name==="IFCPOLYGONALFACESET") {
     mesh=await runIfcIoSteps(ifcPolygonalFaceSetSteps(graph,item,world,scale,remaining),control,"type-polygonal");
    }else if(item.name==="IFCFACETEDBREP"||item.name==="IFCFACETEDBREPWITHVOIDS") {
     mesh=await runIfcIoSteps(ifcFacetedBrepSteps(graph,item,world,scale,remaining),control,"type-facets");
     if(ifcMatrixOrientation(world)<0)await runIfcIoSteps(reverseTypeWinding(mesh),control,"type-facets-orientation");
    }else if(item.name==="IFCSWEPTDISKSOLID") {
     const orientation=ifcMatrixOrientation(world);if(!orientation)throw new IfcStepError("geometry.placement","Finite nonsingular geometry frame required");
     try{
      const bent=await runIfcIoSteps(ifcIndexedBentSweepSteps(graph,item,world,scale,captured.curveSampling,remaining),control,"type-swept-indexed");
      mesh=bent??await runIfcIoSteps(ifcStraightSweptDiskSteps(graph,item,world,scale,captured.curveSampling,remaining),control,"type-swept-disk");
      if(bent)diagnostics.push({code:"geometry.swept-preview",severity:"warning",message:"Bent swept disk is displayed as a sampled surface preview",entityIds:[typeId,map.id,item.id]});
     }catch(error){
      scope.rethrowCallerFailure();
      if(!(error instanceof IfcStepError)||error.code==="io.cancelled")throw error;
      diagnostics.push({code:error.code,severity:"warning",message:error.message,entityIds:[typeId,map.id,item.id]});
      continue;
     }
     if(orientation<0)await runIfcIoSteps(reverseTypeWinding(mesh),control,"type-swept-disk-orientation");
    }else if(item.name==="IFCCSGSOLID") {
     const orientation=ifcMatrixOrientation(world);if(!orientation)throw new IfcStepError("geometry.placement","Finite nonsingular geometry frame required");
     mesh=await runIfcIoSteps(ifcCsgSolidSteps(graph,item,world,scale,captured.curveSampling,remaining),control,"type-csg");
     if(orientation<0)await runIfcIoSteps(reverseTypeWinding(mesh),control,"type-csg-orientation");
    }else if(item.name==="IFCEXTRUDEDAREASOLID") {
     const orientation=ifcMatrixOrientation(world);if(!orientation)throw new IfcStepError("geometry.placement","Finite nonsingular geometry frame required");
     mesh=await runIfcIoSteps(ifcExtrudedAreaSteps(graph,item,world,scale,captured.curveSampling,remaining),control,"type-extrusion");
     if(orientation<0)await runIfcIoSteps(reverseTypeWinding(mesh),control,"type-extrusion-orientation");
    }else if(item.name==="IFCSECTIONEDSOLIDHORIZONTAL") {
     const orientation=ifcMatrixOrientation(world);
     if(!orientation)throw new IfcStepError("geometry.placement","Finite nonsingular geometry frame required");
     try{
      mesh=await runIfcIoSteps(ifcHorizontalSectionedSolidSteps(graph,item,world,scale,captured.curveSampling,remaining,ifcAggregate(representation.args[3]).some(ref=>ref.kind==="reference"&&ref.value===item.id)?representation:undefined),control,"type-sectioned-solid");
     }catch(error){
      scope.rethrowCallerFailure();
      if(!(error instanceof IfcStepError)||error.code==="io.cancelled")throw error;
      diagnostics.push({code:error.code,severity:"warning",message:error.message,entityIds:[typeId,map.id,item.id]});
      continue;
     }
     if(orientation<0)await runIfcIoSteps(reverseTypeWinding(mesh),control,"type-sectioned-solid-orientation");
    }else if(item.name==="IFCREVOLVEDAREASOLID") {
     angleScale??=await ifcPlaneAngleScale(graph,control);
     mesh=await runIfcIoSteps(ifcRevolvedAreaSteps(graph,item,world,scale,angleScale,captured.curveSampling,remaining),control,"type-revolution");
    }else if(item.name==="IFCTRIANGULATEDFACESET") {
     const work=await runIfcIoSteps(IfcTriangulatedFaceWork.captureSteps(graph,item,world,scale,remaining),control,"type-triangulation");
     await runIfcIoSteps(work.verticesSteps(),control,"vertices");
     await runIfcIoSteps(work.normalsSteps(),control,"normals");
     await runIfcIoSteps(work.pnSteps(),control,"pn");
     await runIfcIoSteps(work.trianglesSteps(),control,"triangles");
     await runIfcIoSteps(work.previewValidationSteps(),control,"validation");
     mesh=work.mesh();
    }else {
     diagnostics.push({code:"geometry.type-unsupported-item",severity:"warning",message:"Type preview supports triangulated and polygonal face sets, faceted BReps, supported Boolean expressions and CSG primitives, extruded and revolved area solids, and supported straight sectioned solids",entityIds:[typeId,map.id,item.id]});
     continue;
    }
    const size=mesh.positions.length*3+mesh.indices.length+(mesh.normals?.length??0)*3+(mesh.normalIndices?.length??0);if(size>remaining)throw new IfcStepError("geometry.limit","Type preview exceeds the geometry grant");remaining-=size;meshes.push({...mesh,entityId:item.id,typeId,mapId:map.id,mappingOrigin:origin,name:type.name});
   }
  }
  diagnostics.push({code:"geometry.type-textures-omitted",severity:"warning",message:"Type preview contains geometry only; materials and textures are omitted and closed-solid verification varies by item",entityIds:[typeId]});return{artifact:meshes,fidelity:meshes.length||validEmpty?"partial":"unsupported",diagnostics};
 }catch(error){scope.rethrowCallerFailure();if(error instanceof IfcStepError&&error.code==="io.cancelled")throw error;return{fidelity:"unsupported",diagnostics:[{code:"geometry.type-preview",severity:"error",message:String(error),entityIds:[typeId]}]};}finally{booleanWork?.close();}
}
