/** 🧱 Inspect a type's unambiguous directly associated layer set, read-only. */
import {ifc4AttributeDeclarations,ifc4IsSubtype,ifc4SelectAccepts} from "../🧬️schema/📚️catalog/🟦️.ts";
import type {IfcEntity,IfcSnapshot,IfcValue} from "../🧬️schema/📸️snapshot/🟦️.ts";
import {inspectLayerSet,type MaterialTokenLookup} from "./layer-usage-proof.ts";
import type {TypeMaterialControl} from "./type-material-proof.ts";
const ref=(v:IfcValue|undefined)=>v?.kind==="reference"?v.value:undefined;
function field(entity:IfcEntity,name:string,expected:string,set=false){const fields=ifc4AttributeDeclarations(entity.name),indices=fields?.flatMap((f,i)=>f.name===name&&!f.derived?[i]:[])??[];if(!fields||fields.length!==entity.args.length||indices.length!==1)throw Error("ifc.type-layer.schema");const i=indices[0]!,t=fields[i]!.typeExpr;if(set?t.kind!=="aggregate"||t.aggregate!=="SET"||t.lower!==1||t.item?.kind!=="named"||t.item.name!==expected:t.kind!=="named"||t.name!==expected)throw Error("ifc.type-layer.schema");return entity.args[i]}
/** 🔒 Bind the selected type, relation, occurrence count and revision. */
export async function inspectTypeLayer(snapshot:IfcSnapshot,type:bigint,revision:string,current:()=>string,control:TypeMaterialControl,lookup?:MaterialTokenLookup){
 const source=snapshot.entities,length=source.length;if(!revision||typeof type!=="bigint"||type<=0n||type>18446744073709551615n||length<1||length>131072)throw Error("ifc.type-layer.input");
 const check=()=>{control.signal.throwIfAborted();if(current()!==revision||snapshot.entities!==source||source.length!==length)throw Error("ifc.type-layer.stale")};let work=0;
 const tick=():Promise<void>|undefined=>{if(++work>4000000)throw Error("ifc.type-layer.limit");if(work%256===0){check();control.progress("type-layer-proof",work,4000000);return control.yieldControl().then(check)}};
 const entries=new Map<bigint,IfcEntity>();check();for(const e of source){if(typeof e.id!=="bigint"||e.id<=0n||e.id>18446744073709551615n||typeof e.name!=="string"||e.name.length>64||e.args.length>65536||e.complex?.length||entries.has(e.id))throw Error("ifc.type-layer.entity");entries.set(e.id,e);const pending=tick();if(pending)await pending}
 const selected=entries.get(type);if(!selected||!ifc4IsSubtype(selected.name,"IFCTYPEOBJECT")||!ifc4SelectAccepts("IFCDEFINITIONSELECT",selected.name)||!ifc4SelectAccepts("IFCMATERIALSELECT","IFCMATERIALLAYERSET"))throw Error("ifc.type-layer.owner");
 const members=(e:IfcEntity,name:string,expected:string)=>{const v=field(e,name,expected,true);if(v?.kind!=="aggregate"||v.value.length<1||v.value.length>65536)throw Error("ifc.type-layer.members");return v.value};
 let relation:IfcEntity|undefined,set:IfcEntity|undefined;const occurrences=new Set<bigint>();
 for(const e of source){if(e.name==="IFCRELASSOCIATESMATERIAL"){const related=members(e,"RelatedObjects","IFCDEFINITIONSELECT"),seen=new Set<bigint>();for(const member of related){const id=ref(member),target=id===undefined?undefined:entries.get(id);if(id===undefined||seen.has(id)||!target||!ifc4SelectAccepts("IFCDEFINITIONSELECT",target.name))throw Error("ifc.type-layer.members");seen.add(id);const pending=tick();if(pending)await pending}if(seen.has(type)){const id=ref(field(e,"RelatingMaterial","IFCMATERIALSELECT"));if(relation||related.length!==1||id===undefined)throw Error("ifc.type-layer.ambiguous");relation=e;set=entries.get(id)}}
  if(e.name==="IFCRELDEFINESBYTYPE"&&ref(field(e,"RelatingType","IFCTYPEOBJECT"))===type){for(const member of members(e,"RelatedObjects","IFCOBJECT")){const id=ref(member),occurrence=id===undefined?undefined:entries.get(id);if(id===undefined||!occurrence||!ifc4IsSubtype(occurrence.name,"IFCOBJECT")||occurrences.has(id))throw Error("ifc.type-layer.relation");occurrences.add(id);const pending=tick();if(pending)await pending}}
  const pending=tick();if(pending)await pending;
 }
 if(!relation||!set||set.name!=="IFCMATERIALLAYERSET")throw Error("ifc.type-layer.missing");
 for(const e of source)if(e.name==="IFCRELDEFINESBYTYPE"&&ref(field(e,"RelatingType","IFCTYPEOBJECT"))!==type)for(const member of members(e,"RelatedObjects","IFCOBJECT")){const id=ref(member);if(id!==undefined&&occurrences.has(id))throw Error("ifc.type-layer.relation");const pending=tick();if(pending)await pending}
 const result=await inspectLayerSet(snapshot,set,entries,revision,current,control,lookup);check();return{type,relation:relation.id,occurrences:occurrences.size,set:result};
}
