/** 🧭 Rotate one exclusively owned IFC4.3 occurrence in its parent-local frame. */
import type { IfcEntity,IfcSnapshot,IfcValue } from "../🧬️schema/📸️snapshot/🟦️.ts";
import type { Ifc4x3Mutation } from "../🧬️schema/🧬️mutations/🟦️.ts";
import type { IfcDiff } from "../🧬️schema/🔺️diff/🟦️.ts";
import { captureIfcIoControl,ifcCheckpoint,type IfcIoControl } from "../🚪️io/control.ts";
import { IfcGeometryGraph } from "../🚪️io/geometry.ts";
import { ifcReal } from "../🚪️io/step.ts";
import { declaredField,entityValues } from "./model-fields.ts";
import { inspectLocalPlacement } from "./local-placement.ts";

const maxId=18446744073709551615n;
const reference=(id:bigint):IfcValue=>({kind:"reference",value:id});
const vector=(values:number[]):IfcValue=>({kind:"aggregate",value:values.map(ifcReal)});
const refId=(value:IfcValue|undefined)=>value?.kind==="reference"?value.value:undefined;

/** ↪️ Return a sparse rotation mutation, or undefined when ownership is unsafe or the angle is zero. */
export async function rotateIfc4x3LocalPlacement(snapshot:IfcSnapshot,productId:bigint,angleRadians:number,source:IfcIoControl={}):Promise<Ifc4x3Mutation|undefined>{
 if(typeof angleRadians!=="number"||!Number.isFinite(angleRadians))throw Error("rotation.angle");
 if(angleRadians===0)return undefined;
 const control=captureIfcIoControl(source),admitted=await IfcGeometryGraph.capture(snapshot,control),graph=admitted.artifact;
 if(!graph)return undefined;
 const owner=await inspectLocalPlacement(graph.snapshot,productId,control);
 if(!owner)return undefined;
 const product=graph.lookup(productId),local=product&&graph.lookup(refId(declaredField(product,"OBJECTPLACEMENT").value)??0n);
 if(!local||local.name!=="IFCLOCALPLACEMENT")return undefined;
 const relative=declaredField(local,"RELATIVEPLACEMENT"),axis=graph.lookup(refId(relative.value)??0n);
 if(!axis||axis.name!=="IFCAXIS2PLACEMENT3D")return undefined;
 const up=declaredField(axis,"AXIS"),right=declaredField(axis,"REFDIRECTION");
 let frame;
 try{frame=graph.axis(relative.value);}catch{return undefined;}
 const cosine=Math.cos(angleRadians),sine=Math.sin(angleRadians);
 const rotate=(x:number,y:number,z:number)=>[cosine*x-sine*y,sine*x+cosine*y,z];
 const directions=[{field:up,values:rotate(frame[8],frame[9],frame[10])},{field:right,values:rotate(frame[0],frame[1],frame[2])}];
 const references=new Map<bigint,number>();let maximum=0n,scanned=0;
 for(const row of graph.snapshot.entities){
  if(row.id>maximum)maximum=row.id;
  for(const value of entityValues(row)){
   if(++scanned%1024===0)await ifcCheckpoint(control,"rotation-references",scanned,0);
   if(value.kind==="reference")references.set(value.value,(references.get(value.value)??0)+1);
  }
 }
 const added:NonNullable<NonNullable<IfcDiff["entities"]>["added"]>=[],modified:NonNullable<NonNullable<IfcDiff["entities"]>["modified"]>=[];
 const add=(name:string,args:IfcValue[]):bigint=>{
  if(maximum>=maxId)throw Error("rotation.id-overflow");
  const id=++maximum;added.push({index:graph.snapshot.entities.length+added.length,entity:{id,name,args,complex:[]}});return id;
 };
 const axisShared=!!owner.copy?.axis,axisArgs=[...axis.args];
 for(const direction of directions){
  const id=refId(direction.field.value),entity=id===undefined?undefined:graph.lookup(id);
  if(id!==undefined&&(!entity||entity.name!=="IFCDIRECTION"||entity.complex?.length))return undefined;
  if(!axisShared&&entity&&references.get(entity.id)===1){
   const field=declaredField(entity,"DIRECTIONRATIOS");
   if(field.index<0)return undefined;
   modified.push({id:entity.id,diff:{args:{modified:[{index:field.index,value:vector(direction.values)}]}}});
  }else{
   const next=add("IFCDIRECTION",[vector(direction.values)]);
   axisArgs[direction.field.index]=reference(next);
  }
 }
 if(axisShared){
  const next=add("IFCAXIS2PLACEMENT3D",axisArgs);
  modified.push({id:local.id,diff:{args:{modified:[{index:relative.index,value:reference(next)}]}}});
 }else{
  const changes=directions.filter(direction=>axisArgs[direction.field.index]!==axis.args[direction.field.index]).map(direction=>({index:direction.field.index,value:axisArgs[direction.field.index]!}));
  if(changes.length)modified.push({id:axis.id,diff:{args:{modified:changes}}});
 }
 await ifcCheckpoint(control,"rotation-complete",scanned,scanned);
 return{mutation:"applyDiff",diff:{entities:{...(added.length?{added}:{}),...(modified.length?{modified}:{})}}};
}
