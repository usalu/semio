/** 🗑️ Remove a supported IFC4.3 occurrence through one reversible sparse transaction. */
import type { IfcEntity,IfcSnapshot,IfcValue } from "../🧬️schema/📸️snapshot/🟦️.ts";
import type { IfcDiff } from "../🧬️schema/🔺️diff/🟦️.ts";
import { ifcAttributeDeclarations,ifcIsSubtype } from "../🧬️schema/📚️catalog/🟦️.ts";
import { captureIfcIoControl,ifcCheckpoint,type IfcIoControl } from "../🚪️io/control.ts";
import { IfcGeometryGraph } from "../🚪️io/geometry.ts";
import { declaredField,entityValues } from "./model-fields.ts";

function membership(entity:IfcEntity):{field:string;domain:"product"|"object"|"definition"}|undefined {
 if(entity.name==="IFCRELCONTAINEDINSPATIALSTRUCTURE")return{field:"RELATEDELEMENTS",domain:"product"};
 if(entity.name==="IFCRELDEFINESBYPROPERTIES"||entity.name==="IFCRELDEFINESBYTYPE")return{field:"RELATEDOBJECTS",domain:"object"};
 if(ifcIsSubtype(entity.name,"IFCRELASSOCIATES"))return{field:"RELATEDOBJECTS",domain:"definition"};
}
function admittedMember(entity:IfcEntity,domain:"product"|"object"|"definition"):boolean {
 if(domain==="product")return ifcIsSubtype(entity.name,"IFCPRODUCT");
 if(domain==="object")return ifcIsSubtype(entity.name,"IFCOBJECTDEFINITION");
 return ifcIsSubtype(entity.name,"IFCOBJECTDEFINITION")||ifcIsSubtype(entity.name,"IFCPROPERTYDEFINITION");
}
function* headerValues(snapshot:IfcSnapshot):Generator<IfcValue>{
 for(const args of [snapshot.header.fileDescription,snapshot.header.fileName,snapshot.header.fileSchema])
  yield* entityValues({id:0n,name:"",args,complex:[]});
}

/** 🧬 Remove the occurrence and only its declared inbound memberships, preserving all other records. */
export async function deleteIfc4x3OccurrenceDiff(snapshot:IfcSnapshot,occurrenceId:bigint,source:IfcIoControl={}):Promise<IfcDiff>{
 if(typeof occurrenceId!=="bigint"||occurrenceId<1n)throw Error("delete.input");
 const control=captureIfcIoControl(source),admitted=await IfcGeometryGraph.capture(snapshot,control),graph=admitted.artifact;
 if(!graph)throw Error("delete.graph");
 const target=graph.indexed(occurrenceId),entity=target?.entity;
 if(!target||!entity||entity.complex?.length||!ifcIsSubtype(entity.name,"IFCELEMENT")||ifcIsSubtype(entity.name,"IFCFEATUREELEMENT"))throw Error("delete.occurrence");
 const removed:NonNullable<NonNullable<IfcDiff["entities"]>["removed"]>=[{id:occurrenceId,index:target.ordinal}];
 const modified:NonNullable<NonNullable<IfcDiff["entities"]>["modified"]>=[];
 let scanned=0;
 for(const value of headerValues(graph.snapshot)){if(++scanned%1024===0)await ifcCheckpoint(control,"delete-header",scanned,0);if(value.kind==="reference"&&value.value===occurrenceId)throw Error("delete.inbound");}
 for(const [index,row] of graph.snapshot.entities.entries()){
  if(index%1024===0)await ifcCheckpoint(control,"delete-entities",index,graph.snapshot.entities.length);
  if(row.id===occurrenceId)continue;
  let references=0;
  for(const value of entityValues(row)){
   if(++scanned%1024===0)await ifcCheckpoint(control,"delete-references",scanned,0);
   if(value.kind==="reference"&&value.value===occurrenceId)references++;
  }
  if(!references)continue;
  const kind=membership(row),attributes=ifcAttributeDeclarations(row.name);
  if(!kind||references!==1||row.complex?.length||!attributes||row.args.length!==attributes.length)throw Error("delete.inbound");
  const field=declaredField(row,kind.field);
  if(field.index<0||field.value?.kind!=="aggregate"||!field.value.value.length)throw Error("delete.membership");
  const remaining:IfcValue[]=[],seen=new Set<bigint>();let found=0;
  for(const value of field.value.value){
   if(++scanned%1024===0)await ifcCheckpoint(control,"delete-members",scanned,0);
   const member=value.kind==="reference"?graph.lookup(value.value):undefined;
   if(!member||seen.has(member.id)||!admittedMember(member,kind.domain))throw Error("delete.membership");
   seen.add(member.id);if(member.id===occurrenceId)found++;else remaining.push(value);
  }
  if(found!==1)throw Error("delete.membership");
  if(remaining.length)modified.push({id:row.id,diff:{args:{modified:[{index:field.index,value:{kind:"aggregate",value:remaining}}]}}});
  else removed.push({id:row.id,index});
 }
 const removedIds=new Set(removed.map(row=>row.id)),removedRelations=new Set(removed.filter(row=>row.id!==occurrenceId).map(row=>row.id));
 if(removedRelations.size){
  for(const value of headerValues(graph.snapshot)){if(++scanned%1024===0)await ifcCheckpoint(control,"delete-header",scanned,0);if(value.kind==="reference"&&removedRelations.has(value.value))throw Error("delete.relation-inbound");}
  for(const [index,row] of graph.snapshot.entities.entries()){
   if(index%1024===0)await ifcCheckpoint(control,"delete-relation-owners",index,graph.snapshot.entities.length);
   if(removedIds.has(row.id))continue;
   for(const value of entityValues(row)){
    if(++scanned%1024===0)await ifcCheckpoint(control,"delete-relation-references",scanned,0);
    if(value.kind==="reference"&&removedRelations.has(value.value))throw Error("delete.relation-inbound");
   }
  }
 }
 removed.sort((a,b)=>a.index-b.index);
 await ifcCheckpoint(control,"delete-complete",scanned,scanned);
 return{entities:{removed,...modified.length?{modified}:{}}};
}
