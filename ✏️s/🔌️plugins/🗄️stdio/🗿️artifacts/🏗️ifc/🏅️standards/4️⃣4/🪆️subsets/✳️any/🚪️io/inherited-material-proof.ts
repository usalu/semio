/** 🛁 Discover one bounded, read-only IFC4 occurrence-to-type material path. */
import {ifc4AttributeDeclarations,ifc4IsSubtype} from "../🧬️schema/📚️catalog/🟦️.ts";
import type {IfcEntity,IfcSnapshot,IfcValue} from "../🧬️schema/📸️snapshot/🟦️.ts";
import {inspectTypeMaterialDisplay,type TypeMaterialControl} from "./type-material-proof.ts";
const ref=(v:IfcValue|undefined)=>v?.kind==="reference"?v.value:undefined;
function slot(entity:IfcEntity,name:string,expected:string,aggregate=false){
 const fields=ifc4AttributeDeclarations(entity.name),indices=fields?.flatMap((f,i)=>f.name===name&&!f.derived?[i]:[])??[];
 if(!fields||fields.length!==entity.args.length||indices.length!==1)throw Error("ifc.inherited-material.declaration");
 const index=indices[0]!,t=fields[index]!.typeExpr;
 if(aggregate?t.kind!=="aggregate"||t.aggregate!=="SET"||t.lower!==1||t.item?.kind!=="named"||t.item.name!==expected:t.kind!=="named"||t.name!==expected)throw Error("ifc.inherited-material.declaration");
 return index;
}
/** 🔎 Resolve the selected occurrence without promoting it to an editing authority. */
export async function inspectInheritedTypeMaterial(snapshot:IfcSnapshot,occurrence:bigint,revision:string,current:()=>string,control:TypeMaterialControl){
 const source=snapshot.entities,length=source.length;if(typeof occurrence!=="bigint"||occurrence<1n||occurrence>18446744073709551615n||!revision||length<1||length>131072)throw Error("ifc.inherited-material.input");
 const check=()=>{control.signal.throwIfAborted();if(current()!==revision||snapshot.entities!==source||source.length!==length)throw Error("ifc.inherited-material.stale")};let work=0;
 const step=():Promise<void>|undefined=>{if(++work>4000000)throw Error("ifc.inherited-material.limit");if(work%256===0){check();control.progress("inherited-material-proof",work,0);return control.yieldControl().then(check)}};
 const entities=new Map<bigint,IfcEntity>();check();
 for(const entity of source){if(typeof entity.id!=="bigint"||entity.id<1n||entity.id>18446744073709551615n||entity.args.length>65536||entity.complex?.length||entities.has(entity.id))throw Error("ifc.inherited-material.entity");entities.set(entity.id,entity);const pending=step();if(pending)await pending}
 const selected=entities.get(occurrence);if(!selected||!ifc4IsSubtype(selected.name,"IFCOBJECT")||ifc4IsSubtype(selected.name,"IFCTYPEOBJECT"))throw Error("ifc.inherited-material.occurrence");
 let type:bigint|undefined,typeRelation:bigint|undefined,direct=0;
 for(const entity of source){
  if(entity.name==="IFCRELDEFINESBYTYPE"){
   const related=entity.args[slot(entity,"RelatedObjects","IFCOBJECT",true)],owner=ref(entity.args[slot(entity,"RelatingType","IFCTYPEOBJECT")]);if(related?.kind!=="aggregate"||!related.value.length||related.value.length>65536)throw Error("ifc.inherited-material.members");
   const seen=new Set<bigint>();let contains=false;
   for(const value of related.value){const id=ref(value),item=id===undefined?undefined:entities.get(id);if(id===undefined||!item||!ifc4IsSubtype(item.name,"IFCOBJECT")||ifc4IsSubtype(item.name,"IFCTYPEOBJECT")||seen.has(id))throw Error("ifc.inherited-material.members");seen.add(id);if(id===occurrence)contains=true;const pending=step();if(pending)await pending}
   if(contains){const item=owner===undefined?undefined:entities.get(owner);if(type!==undefined||owner===undefined||!item||!ifc4IsSubtype(item.name,"IFCTYPEOBJECT"))throw Error("ifc.inherited-material.ambiguous");type=owner;typeRelation=entity.id}
  }else if(entity.name==="IFCRELASSOCIATESMATERIAL"){
   const related=entity.args[slot(entity,"RelatedObjects","IFCDEFINITIONSELECT",true)];if(related?.kind!=="aggregate"||!related.value.length||related.value.length>65536)throw Error("ifc.inherited-material.members");
   for(const value of related.value){if(ref(value)===occurrence)direct++;const pending=step();if(pending)await pending}
  }
  const pending=step();if(pending)await pending;
 }
 if(direct||type===undefined||typeRelation===undefined)throw Error("ifc.inherited-material.ambiguous");
 const material=await inspectTypeMaterialDisplay(snapshot,type,revision,current,control);check();
 return{occurrence,type,typeRelation,relation:material.relation,material:material.material,value:material.value,occurrences:material.occurrences,editable:material.editable};
}
