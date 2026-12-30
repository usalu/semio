/** 🛁 Prove a private direct IFC4 type material and its affected occurrences. */
import {ifc4AttributeDeclarations,ifc4IsSubtype,ifc4SelectAccepts} from "../🧬️schema/📚️catalog/🟦️.ts";
import type {IfcEntity,IfcSnapshot,IfcValue} from "../🧬️schema/📸️snapshot/🟦️.ts";
import {validateLabelPayload} from "../../../../../🔎️details/✏️edit/private_label.ts";
export interface TypeMaterialAddress {type:bigint;relation:bigint;material:bigint}
export interface TypeMaterialControl {signal:AbortSignal;yieldControl:()=>Promise<void>;progress:(phase:string,completed:number,total:number)=>void}
const ref=(v:IfcValue|undefined)=>v?.kind==="reference"?v.value:undefined;
function slot(entity:IfcEntity,name:string,expected:string,aggregate=false){
 const fields=ifc4AttributeDeclarations(entity.name),indices=fields?.flatMap((f,i)=>f.name===name&&!f.derived?[i]:[])??[];
 if(!fields||fields.length!==entity.args.length||indices.length!==1)throw Error("ifc.type-material.declaration");
 const index=indices[0]!,t=fields[index]!.typeExpr;
 if(aggregate?t.kind!=="aggregate"||t.aggregate!=="SET"||t.lower!==1||t.item?.kind!=="named"||t.item.name!==expected:t.kind!=="named"||t.name!==expected)throw Error("ifc.type-material.declaration");
 return index;
}
/** 🔒 Bind material and type to the same current source-owned graph. */
async function inspectTypeMaterialGraph(snapshot:IfcSnapshot,address:TypeMaterialAddress,revision:string,current:()=>string,control:TypeMaterialControl){
 const source=snapshot.entities,length=source.length,ids=[address.type,address.relation,address.material];if(!revision||length<1||length>131072||ids.some(x=>typeof x!=="bigint"||x<1n||x>18446744073709551615n)||new Set(ids).size!==3)throw Error("ifc.type-material.input");
 const check=()=>{control.signal.throwIfAborted();if(current()!==revision||snapshot.entities!==source||source.length!==length)throw Error("ifc.type-material.stale")};let work=0;
 const step=():Promise<void>|undefined=>{if(++work>4000000)throw Error("ifc.type-material.limit");if(work%256===0){check();control.progress("type-material-proof",work,4000000);return control.yieldControl().then(check)}};
 const entries=new Map<bigint,{entity:IfcEntity;index:number}>();
 for(const [index,entity] of source.entries()){if(typeof entity.id!=="bigint"||entity.id<1n||entity.id>18446744073709551615n||typeof entity.name!=="string"||entity.name.length>64||entity.args.length>65536||entries.has(entity.id)||entity.complex?.length)throw Error("ifc.type-material.entity");entries.set(entity.id,{entity,index});const pending=step();if(pending)await pending}
 const get=(id:bigint,name?:string)=>{const entry=entries.get(id);if(!entry||name&&entry.entity.name!==name)throw Error("ifc.type-material.owner");return entry};
 const owner=get(address.type).entity,relation=get(address.relation,"IFCRELASSOCIATESMATERIAL").entity,material=get(address.material,"IFCMATERIAL");
 if(!ifc4IsSubtype(owner.name,"IFCTYPEOBJECT")||!ifc4SelectAccepts("IFCDEFINITIONSELECT",owner.name)||!ifc4SelectAccepts("IFCMATERIALSELECT","IFCMATERIAL"))throw Error("ifc.type-material.owner");
 const members=(entity:IfcEntity,name:string,expected:string)=>{const value=entity.args[slot(entity,name,expected,true)];if(value?.kind!=="aggregate"||!value.value.length||value.value.length>65536)throw Error("ifc.type-material.members");return value.value};
 const related=members(relation,"RelatedObjects","IFCDEFINITIONSELECT");if(related.length!==1||ref(related[0])!==address.type||ref(relation.args[slot(relation,"RelatingMaterial","IFCMATERIALSELECT")])!==address.material)throw Error("ifc.type-material.association");
 const index=slot(material.entity,"Name","IFCLABEL"),value=material.entity.args[index];if(value?.kind!=="string")throw Error("ifc.type-material.value");const text=validateLabelPayload({value:value.value},"IFC4");if([...text].length>255)throw Error("ifc.type-material.length");
 let materialIncoming=0,relationIncoming=0,sourceId:bigint|undefined,direct=0;const occurrences=new Set<bigint>();
 for(const entity of source){
  if(entity.name==="IFCRELASSOCIATESMATERIAL"&&members(entity,"RelatedObjects","IFCDEFINITIONSELECT").some(v=>ref(v)===address.type))direct++;
  if(entity.name==="IFCRELDEFINESBYTYPE"&&ref(entity.args[slot(entity,"RelatingType","IFCTYPEOBJECT")])===address.type){
   for(const v of members(entity,"RelatedObjects","IFCOBJECT")){const id=ref(v),occ=id===undefined?undefined:entries.get(id)?.entity;if(id===undefined||!occ||!ifc4IsSubtype(occ.name,"IFCOBJECT")||occurrences.has(id))throw Error("ifc.type-material.relation");occurrences.add(id);const pending=step();if(pending)await pending}
  }
  const stack=[entity.args.values()];while(stack.length){const next=stack.at(-1)!.next();if(next.done){stack.pop();continue}const v=next.value,id=ref(v);if(id===address.material){materialIncoming++;sourceId??=entity.id}if(id===address.relation)relationIncoming++;if(v.kind==="aggregate"||v.kind==="typedValue"){if(stack.length>=64)throw Error("ifc.type-material.limit");stack.push((v.kind==="aggregate"?v.value:v.value.items).values())}const pending=step();if(pending)await pending}
 }
 if(relationIncoming!==0||direct!==1)throw Error("ifc.type-material.shared");const editable=materialIncoming===1&&sourceId===address.relation;
 for(const entity of source)if(entity.name==="IFCRELDEFINESBYTYPE"&&ref(entity.args[slot(entity,"RelatingType","IFCTYPEOBJECT")])!==address.type)for(const v of members(entity,"RelatedObjects","IFCOBJECT")){const id=ref(v);if(id!==undefined&&occurrences.has(id))throw Error("ifc.type-material.relation");const pending=step();if(pending)await pending}
 check();return{value:text,slot:index,index:material.index,occurrences:occurrences.size,editable};
}
/** 🔒 Re-prove exclusive material custody for every write. */
export async function proveTypeMaterial(snapshot:IfcSnapshot,address:TypeMaterialAddress,revision:string,current:()=>string,control:TypeMaterialControl){const proof=await inspectTypeMaterialGraph(snapshot,address,revision,current,control);if(!proof.editable)throw Error("ifc.type-material.shared");return proof;}
/** 🔎 Discover only the explicitly selected type's direct material. */
async function discoverTypeMaterial(snapshot:IfcSnapshot,type:bigint,revision:string,current:()=>string,control:TypeMaterialControl){
 const source=snapshot.entities,length=source.length;if(typeof type!=="bigint"||type<1n||!revision||length<1||length>131072)throw Error("ifc.type-material.input");
 const check=()=>{control.signal.throwIfAborted();if(current()!==revision||snapshot.entities!==source||source.length!==length)throw Error("ifc.type-material.stale")};let target:TypeMaterialAddress|undefined,work=0;check();
 for(const entity of source){if(entity.name==="IFCRELASSOCIATESMATERIAL"){
  const related=entity.args[slot(entity,"RelatedObjects","IFCDEFINITIONSELECT",true)],material=entity.args[slot(entity,"RelatingMaterial","IFCMATERIALSELECT")];if(related?.kind!=="aggregate"||related.value.length>65536)throw Error("ifc.type-material.members");
  for(const item of related.value){if(++work>4000000)throw Error("ifc.type-material.limit");if(ref(item)===type){if(target||ref(material)===undefined)throw Error("ifc.type-material.shared");target={type,relation:entity.id,material:ref(material)!}}if(work%256===0){check();control.progress("type-material-discovery",work,0);await control.yieldControl();check()}}
 }if(++work>4000000)throw Error("ifc.type-material.limit");if(work%256===0){check();control.progress("type-material-discovery",work,0);await control.yieldControl();check()}}
 if(!target)throw Error("ifc.type-material.missing");return target;
}

/** 🪟 Present one unambiguous association without granting write custody. */
export async function inspectTypeMaterialDisplay(snapshot:IfcSnapshot,type:bigint,revision:string,current:()=>string,control:TypeMaterialControl){const target=await discoverTypeMaterial(snapshot,type,revision,current,control);return{...target,...await inspectTypeMaterialGraph(snapshot,target,revision,current,control)};}
/** 🔒 Discover a private material for the existing edit path. */
export async function inspectTypeMaterial(snapshot:IfcSnapshot,type:bigint,revision:string,current:()=>string,control:TypeMaterialControl){const target=await discoverTypeMaterial(snapshot,type,revision,current,control);return{...target,...await proveTypeMaterial(snapshot,target,revision,current,control)};}
