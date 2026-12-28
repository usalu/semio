/** 🗺️ Discover direct indexed triangle texture maps from one admitted graph index. */
import type {IfcSnapshot} from "../🧬️schema/📸️snapshot/🟦️.ts";
import {IfcGeometryGraph,type IfcExchangeOutcome} from "./geometry.ts";
import {captureIfcGeometryControl,type IfcGeometryControl} from "./geometry/control.ts";
import {captureIfcIoControlScope,runIfcIoSteps} from "./control.ts";
import {ifcCheckpoint,IfcStepError} from "./step.ts";
import {ifcGeometryEntity,ifcGeometryFieldSteps} from "./geometry/source.ts";
export interface IfcDirectTextureMap {itemId:bigint;mapId?:bigint}
/** 🔎️ Preserve caller order while refusing ambiguous or malformed direct map candidates. */
export async function discoverIfc4x3TextureMaps(snapshot:IfcSnapshot,itemIds:readonly bigint[],control:IfcGeometryControl={}):Promise<IfcExchangeOutcome<IfcDirectTextureMap[]>>{
 const captured=captureIfcGeometryControl(control),scope=captureIfcIoControlScope(captured);control=scope.control;if(itemIds.length>4096||itemIds.length>control.maxValues!)throw new IfcStepError("texture.limit","Item list exceeds the 4096-item or original value grant");const ids=Array.from(itemIds);const admitted=await scope.run(()=>IfcGeometryGraph.capture(snapshot,control));if(!admitted.artifact)return{fidelity:admitted.fidelity,diagnostics:admitted.diagnostics};return scope.run(()=>discoverIfc4x3TextureMapsFromGraph(admitted.artifact!,ids,control));
}
/** 🧵️ Discover from one already admitted graph index. */
export async function discoverIfc4x3TextureMapsFromGraph(graph:IfcGeometryGraph,itemIds:readonly bigint[],control:IfcGeometryControl={}):Promise<IfcExchangeOutcome<IfcDirectTextureMap[]>>{
 const captured=captureIfcGeometryControl(control),scope=captureIfcIoControlScope(captured);control=scope.control;if(itemIds.length>4096||itemIds.length>control.maxValues!)throw new IfcStepError("texture.limit","Item list exceeds the 4096-item or original value grant");const ids=Array.from(itemIds),result:IfcDirectTextureMap[]=[];
 try{for(let i=0;i<ids.length;i++){if(i%(control.batchSize!)===0)await ifcCheckpoint(control,"texture-discovery",i,ids.length);const itemId=ids[i]!;const item=graph.lookup(itemId);if(!item)throw new IfcStepError("texture.item","Texture target is missing");ifcGeometryEntity(item,["IFCTRIANGULATEDFACESET"]);let mapId:bigint|undefined;for(const map of graph.textureMapsFor(itemId)){if(mapId!==undefined)return{fidelity:"unsupported",diagnostics:[{code:"texture.map-ambiguous",severity:"error",message:"More than one indexed triangle texture map targets this item",entityIds:[itemId,mapId,map.id]}]};ifcGeometryEntity(map,["IFCINDEXEDTRIANGLETEXTUREMAP"]);const target=await runIfcIoSteps(ifcGeometryFieldSteps(graph,map,"IFCINDEXEDTEXTUREMAP","MappedTo"),control,"texture-declaration");if(target.kind!=="reference"||target.value!==itemId)throw new IfcStepError("texture.target","Texture target differs from its index");mapId=map.id;}result.push({itemId,mapId});}await ifcCheckpoint(control,"texture-discovery",ids.length,ids.length);return{artifact:result,fidelity:"partial",diagnostics:[]};}
 catch(error){scope.rethrowCallerFailure();if(error instanceof IfcStepError&&error.code==="io.cancelled")throw error;return{fidelity:"unsupported",diagnostics:[{code:"texture.discovery-unsupported",severity:"error",message:String(error),entityIds:[]}]};}
}
