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
 let filledOpening:bigint|undefined;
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
  const attributes=ifcAttributeDeclarations(row.name);
  if(row.name==="IFCRELFILLSELEMENT"&&(ifcIsSubtype(entity.name,"IFCDOOR")||ifcIsSubtype(entity.name,"IFCWINDOW"))){
   const host=declaredField(row,"RELATINGOPENINGELEMENT").value,member=declaredField(row,"RELATEDBUILDINGELEMENT").value;
   const opening=host?.kind==="reference"?graph.lookup(host.value):undefined;
   if(filledOpening!==undefined||references!==1||row.complex?.length||row.args.length!==attributes?.length||
      member?.kind!=="reference"||member.value!==occurrenceId||opening?.name!=="IFCOPENINGELEMENT"||opening.complex?.length)throw Error("delete.fill");
   filledOpening=opening.id;
   removed.push({id:row.id,index});
   continue;
  }
  const kind=membership(row);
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
   if(filledOpening!==undefined&&row.name==="IFCRELFILLSELEMENT"){
    const opening=declaredField(row,"RELATINGOPENINGELEMENT").value;
    if(opening?.kind==="reference"&&opening.value===filledOpening)throw Error("delete.fill");
   }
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

/** ✂️ Remove one unfilled opening and its sole authenticated wall void relation. */
export async function removeWallOpeningDiff(snapshot: IfcSnapshot, openingId: bigint, source: IfcIoControl = {}, expectedHost?: bigint) {
  if (typeof openingId !== "bigint" || openingId < 1n ||
      (expectedHost !== undefined && (typeof expectedHost !== "bigint" || expectedHost < 1n || expectedHost === openingId))) {
    throw Error("opening-remove.input");
  }
  const control = captureIfcIoControl(source);
  const graph = (await IfcGeometryGraph.capture(snapshot, control)).artifact;
  if (!graph) throw Error("opening-remove.graph");
  const opening = graph.indexed(openingId);
  const valid = (row: IfcEntity | undefined, name: string) => {
    const attributes = ifcAttributeDeclarations(name);
    return !!row && row.name === name && !row.complex?.length && !!attributes && row.args.length === attributes.length;
  };
  if (!opening || !valid(opening.entity, "IFCOPENINGELEMENT")) throw Error("opening-remove.target");

  let scanned = 0;
  let relation: { id: bigint; index: number } | undefined;
  let hostId: bigint | undefined;
  const ids = new Set<bigint>();
  for (const [index, row] of graph.snapshot.entities.entries()) {
    if (index % 1024 === 0) await ifcCheckpoint(control, "opening-remove-relations", index, graph.snapshot.entities.length);
    if (ids.has(row.id)) throw Error("opening-remove.duplicate");
    ids.add(row.id);
    if (row.name !== "IFCRELVOIDSELEMENT") continue;
    let references = 0;
    for (const value of entityValues(row)) {
      if (++scanned % 1024 === 0) await ifcCheckpoint(control, "opening-remove-values", scanned, 0);
      if (value.kind === "reference" && value.value === openingId) references++;
    }
    if (!references) continue;
    const related = declaredField(row, "RELATEDOPENINGELEMENT").value;
    const relating = declaredField(row, "RELATINGBUILDINGELEMENT").value;
    if (relation || !valid(row, "IFCRELVOIDSELEMENT") || references !== 1 ||
        related?.kind !== "reference" || related.value !== openingId || relating?.kind !== "reference" ||
        (expectedHost !== undefined && relating.value !== expectedHost)) throw Error("opening-remove.relation");
    relation = { id: row.id, index };
    hostId = relating.value;
  }
  if (!relation || hostId === undefined || !valid(graph.lookup(hostId), "IFCWALL")) throw Error("opening-remove.relation");

  const removedIds = new Set([openingId, relation.id]);
  for (const value of headerValues(graph.snapshot)) {
    if (++scanned % 1024 === 0) await ifcCheckpoint(control, "opening-remove-header", scanned, 0);
    if (value.kind === "reference" && removedIds.has(value.value)) throw Error("opening-remove.inbound");
  }
  for (const [index, row] of graph.snapshot.entities.entries()) {
    if (index % 1024 === 0) await ifcCheckpoint(control, "opening-remove-references", index, graph.snapshot.entities.length);
    if (row.id === relation.id) continue;
    for (const value of entityValues(row)) {
      if (++scanned % 1024 === 0) await ifcCheckpoint(control, "opening-remove-values", scanned, 0);
      if (value.kind === "reference" && removedIds.has(value.value)) throw Error("opening-remove.inbound");
    }
  }
  await ifcCheckpoint(control, "opening-remove-complete", scanned, scanned);
  const removed = [{ id: openingId, index: opening.ordinal }, relation].sort((a, b) => a.index - b.index);
  return { diff: { entities: { removed } }, hostId };
}
