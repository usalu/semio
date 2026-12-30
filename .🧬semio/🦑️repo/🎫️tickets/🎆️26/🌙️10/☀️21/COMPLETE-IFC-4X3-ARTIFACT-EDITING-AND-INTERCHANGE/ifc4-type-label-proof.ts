/** 🪟 Prove a private IFC4 type label and count its explicit occurrence assignments. */
import { ifc4AttributeDeclarations, ifc4IsSubtype, ifc4ResolveType, ifc4SelectAccepts } from "../🧬️schema/📚️catalog/🟦️.ts";
import type { IfcEntity, IfcSnapshot, IfcValue } from "../🧬️schema/📸️snapshot/🟦️.ts";
import { validateLabelPayload } from "../../../../../🔎️details/✏️edit/private_label.ts";
export interface TypeLabelAddress { type: bigint; set: bigint; property: bigint }
export interface TypeLabelControl { signal: AbortSignal; yieldControl: () => Promise<void>; progress: (phase: string, completed: number, total: number) => void }
const ref=(v:IfcValue|undefined)=>v?.kind==="reference"?v.value:undefined;
function slot(entity:IfcEntity,name:string,expected:string,aggregate=false) {
 const fields=ifc4AttributeDeclarations(entity.name),indices=fields?.flatMap((f,i)=>f.name===name&&!f.derived?[i]:[])??[];
 if(!fields||fields.length!==entity.args.length||indices.length!==1)throw Error("ifc.type-label.declaration");
 const index=indices[0]!,expr=fields[index]!.typeExpr;
 if(aggregate?expr.kind!=="aggregate"||expr.aggregate!=="SET"||expr.lower!==1||expr.item?.kind!=="named"||expr.item.name!==expected:expr.kind!=="named"||expr.name!==expected)throw Error("ifc.type-label.declaration");
 return index;
}
/** 🔒 Capture the exact type/set/property chain and count only validated occurrence links. */
export async function proveTypeLabel(snapshot:IfcSnapshot,address:TypeLabelAddress,revision:string,current:()=>string,control:TypeLabelControl) {
 const length=snapshot.entities.length;if(!revision||length<1||length>131072||[address.type,address.set,address.property].some(id=>typeof id!=="bigint"||id<1n||id>18446744073709551615n)||new Set([address.type,address.set,address.property]).size!==3)throw Error("ifc.type-label.input");
 const check=()=>{control.signal.throwIfAborted();if(current()!==revision||snapshot.entities.length!==length)throw Error("ifc.type-label.stale")};let work=0;
 const step=():Promise<void>|undefined=>{if(++work>4000000)throw Error("ifc.type-label.limit");if(work%256===0){check();control.progress("type-label-proof",work,4000000);return control.yieldControl().then(check)}};
 const entries=new Map<bigint,{entity:IfcEntity;index:number}>();
 for(const [index,entity] of snapshot.entities.entries()){if(typeof entity.id!=="bigint"||entity.id<1n||entity.id>18446744073709551615n||typeof entity.name!=="string"||entity.name.length>64||entity.args.length>65536||entries.has(entity.id)||entity.complex?.length)throw Error("ifc.type-label.entity");entries.set(entity.id,{entity,index});const pending=step();if(pending)await pending}
 const get=(id:bigint,name?:string)=>{const entry=entries.get(id);if(!entry||name&&entry.entity.name!==name)throw Error("ifc.type-label.owner");return entry};
 const owner=get(address.type).entity,set=get(address.set,"IFCPROPERTYSET").entity,property=get(address.property,"IFCPROPERTYSINGLEVALUE");
 if(!ifc4IsSubtype(owner.name,"IFCTYPEOBJECT"))throw Error("ifc.type-label.owner");
 const members=(entity:IfcEntity,name:string,expected:string)=>{const value=entity.args[slot(entity,name,expected,true)];if(value?.kind!=="aggregate"||!value.value.length||value.value.length>65536)throw Error("ifc.type-label.members");return value.value};
 const unique=async(values:readonly IfcValue[],expected:bigint,kind:string)=>{const ids=new Set<bigint>();for(const value of values){const id=ref(value),entity=id===undefined?undefined:entries.get(id)?.entity;if(id===undefined||!entity||!ifc4IsSubtype(entity.name,kind)||ids.has(id))throw Error("ifc.type-label.members");ids.add(id);const pending=step();if(pending)await pending}if(!ids.has(expected))throw Error("ifc.type-label.members")};
 await unique(members(owner,"HasPropertySets","IFCPROPERTYSETDEFINITION"),address.set,"IFCPROPERTYSETDEFINITION");await unique(members(set,"HasProperties","IFCPROPERTY"),address.property,"IFCPROPERTY");
 const index=slot(property.entity,"NominalValue","IFCVALUE"),value=property.entity.args[index];
 if(property.entity.args[slot(property.entity,"Unit","IFCUNIT")]?.kind!=="unset")throw Error("ifc.type-label.value");
 const domain=ifc4ResolveType({kind:"named",name:"IFCLABEL",width:null,fixed:false});
 if(!ifc4SelectAccepts("IFCVALUE","IFCLABEL")||domain?.kind!=="named"||domain.name!=="STRING"||domain.width!==255||value?.kind!=="typedValue"||value.value.name!=="IFCLABEL"||value.value.items.length!==1||value.value.items[0]?.kind!=="string")throw Error("ifc.type-label.value");
 const text=validateLabelPayload({value:value.value.items[0].value},"IFC4"),incoming=new Map([[address.set,[] as bigint[]],[address.property,[] as bigint[]]]),occurrences=new Set<bigint>();
 for(const entity of snapshot.entities){
  if(entity.name==="IFCRELDEFINESBYTYPE"&&ref(entity.args[slot(entity,"RelatingType","IFCTYPEOBJECT")])===address.type){
   for(const value of members(entity,"RelatedObjects","IFCOBJECT")){const id=ref(value),related=id===undefined?undefined:entries.get(id)?.entity;if(id===undefined||!related||!ifc4IsSubtype(related.name,"IFCOBJECT")||ifc4IsSubtype(related.name,"IFCTYPEOBJECT")||occurrences.has(id))throw Error("ifc.type-label.relation");occurrences.add(id);const pending=step();if(pending)await pending}
  }
  const stack=[entity.args.values()];while(stack.length){const next=stack.at(-1)!.next();if(next.done){stack.pop();continue}const v=next.value,id=ref(v);if(id!==undefined)incoming.get(id)?.push(entity.id);if(v.kind==="aggregate"||v.kind==="typedValue"){if(stack.length>=64)throw Error("ifc.type-label.limit");stack.push((v.kind==="aggregate"?v.value:v.value.items).values())}const pending=step();if(pending)await pending}
 }
 if(incoming.get(address.set)?.length!==1||incoming.get(address.set)?.[0]!==address.type||incoming.get(address.property)?.length!==1||incoming.get(address.property)?.[0]!==address.set)throw Error("ifc.type-label.shared");
 for(const entity of snapshot.entities)if(entity.name==="IFCRELDEFINESBYTYPE"&&ref(entity.args[slot(entity,"RelatingType","IFCTYPEOBJECT")])!==address.type)for(const value of members(entity,"RelatedObjects","IFCOBJECT")){const id=ref(value);if(id!==undefined&&occurrences.has(id))throw Error("ifc.type-label.relation");const pending=step();if(pending)await pending}
 check();return {value:text,slot:index,index:property.index,occurrences:occurrences.size};
}
