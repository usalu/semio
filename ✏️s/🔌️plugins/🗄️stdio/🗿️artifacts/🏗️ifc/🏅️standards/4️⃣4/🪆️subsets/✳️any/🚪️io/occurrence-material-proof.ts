/** 🏢 Inspect one direct IFC4 occurrence material, otherwise resolve its type. */
import {ifc4AttributeDeclarations,ifc4IsSubtype,ifc4SelectAccepts} from "../🧬️schema/📚️catalog/🟦️.ts";
import type {IfcEntity,IfcSnapshot,IfcValue} from "../🧬️schema/📸️snapshot/🟦️.ts";
import {validateLabelPayload} from "../../../../../🔎️details/✏️edit/private_label.ts";
import {inspectInheritedTypeMaterial} from "./inherited-material-proof.ts";
import {inspectLayerUsage,type MaterialTokenLookup} from "./layer-usage-proof.ts";
import type {TypeMaterialControl} from "./type-material-proof.ts";
const ref=(v:IfcValue|undefined)=>v?.kind==="reference"?v.value:undefined;
function slot(entity:IfcEntity,name:string,expected:string,aggregate=false){
 const fields=ifc4AttributeDeclarations(entity.name),indices=fields?.flatMap((f,i)=>f.name===name&&!f.derived?[i]:[])??[];
 if(!fields||fields.length!==entity.args.length||indices.length!==1)throw Error("ifc.occurrence-material.declaration");
 const index=indices[0]!,t=fields[index]!.typeExpr;
 if(aggregate?t.kind!=="aggregate"||t.aggregate!=="SET"||t.lower!==1||t.item?.kind!=="named"||t.item.name!==expected:t.kind!=="named"||t.name!==expected)throw Error("ifc.occurrence-material.declaration");return index;
}
/** 🔎 Direct associations are displayed without conferring any mutation authority. */
export async function inspectOccurrenceMaterial(snapshot:IfcSnapshot,occurrence:bigint,revision:string,current:()=>string,control:TypeMaterialControl,lookup?:MaterialTokenLookup){
 const source=snapshot.entities,length=source.length;if(typeof occurrence!=="bigint"||occurrence<1n||occurrence>18446744073709551615n||!revision||length<1||length>131072)throw Error("ifc.occurrence-material.input");
 const check=()=>{control.signal.throwIfAborted();if(current()!==revision||snapshot.entities!==source||source.length!==length)throw Error("ifc.occurrence-material.stale")};let work=0;
 const step=():Promise<void>|undefined=>{if(++work>4000000)throw Error("ifc.occurrence-material.limit");if(work%256===0){check();control.progress("occurrence-material-proof",work,0);return control.yieldControl().then(check)}};
 const choices:{id:bigint;name:string}[]= [];let choicesTruncated=false;const entities=new Map<bigint,IfcEntity>();check();for(const entity of source){if(typeof entity.id!=="bigint"||entity.id<1n||entity.id>18446744073709551615n||entity.args.length>65536||entity.complex?.length||entities.has(entity.id))throw Error("ifc.occurrence-material.entity");entities.set(entity.id,entity);if(entity.name==="IFCMATERIAL"){try{const value=entity.args[slot(entity,"Name","IFCLABEL")];if(value?.kind==="string"&&value.value.length<=510){const name=validateLabelPayload({value:value.value},"IFC4");if(name.trim()&&[...name].length<=255){if(choices.length<256)choices.push({id:entity.id,name});else choicesTruncated=true}}}catch{}}const pending=step();if(pending)await pending}
 const selected=entities.get(occurrence);if(!selected||!ifc4IsSubtype(selected.name,"IFCOBJECT")||ifc4IsSubtype(selected.name,"IFCTYPEOBJECT"))throw Error("ifc.occurrence-material.occurrence");
 let direct:{entity:IfcEntity;members:readonly IfcValue[]}|undefined;
 for(const entity of source){if(entity.name==="IFCRELASSOCIATESMATERIAL"){
  const related=entity.args[slot(entity,"RelatedObjects","IFCDEFINITIONSELECT",true)];if(related?.kind!=="aggregate"||!related.value.length||related.value.length>65536)throw Error("ifc.occurrence-material.members");
  let contains=false;for(const value of related.value){if(ref(value)===occurrence)contains=true;const pending=step();if(pending)await pending}if(contains){if(direct)throw Error("ifc.occurrence-material.ambiguous");direct={entity,members:related.value}}
 }const pending=step();if(pending)await pending}
 if(!direct){const inherited=await inspectInheritedTypeMaterial(snapshot,occurrence,revision,current,control);check();return{scope:"type" as const,...inherited}}
 const seen=new Set<bigint>();for(const member of direct.members){const id=ref(member),entity=id===undefined?undefined:entities.get(id);if(id===undefined||!entity||!ifc4SelectAccepts("IFCDEFINITIONSELECT",entity.name)||seen.has(id))throw Error("ifc.occurrence-material.members");seen.add(id);const pending=step();if(pending)await pending}
 const materialId=ref(direct.entity.args[slot(direct.entity,"RelatingMaterial","IFCMATERIALSELECT")]),material=materialId===undefined?undefined:entities.get(materialId);if(!material||!ifc4SelectAccepts("IFCMATERIALSELECT",material.name))throw Error("ifc.occurrence-material.material");if(material.name==="IFCMATERIALLAYERSETUSAGE"){const layerUsage=await inspectLayerUsage(snapshot,material,entities,revision,current,control,lookup);check();return{scope:"occurrence" as const,occurrence,relation:direct.entity.id,material:material.id,value:layerUsage.setName??"",affected:seen.size,layerUsage}}if(material.name!=="IFCMATERIAL")throw Error("ifc.occurrence-material.material");
 const value=material.args[slot(material,"Name","IFCLABEL")];if(value?.kind!=="string")throw Error("ifc.occurrence-material.value");const text=validateLabelPayload({value:value.value},"IFC4");if([...text].length>255)throw Error("ifc.occurrence-material.length");check();const alternatives=choices.filter(choice=>choice.id!==material.id);return{scope:"occurrence" as const,occurrence,relation:direct.entity.id,material:material.id,value:text,affected:seen.size,...(seen.size===1&&alternatives.length?{replacementChoices:alternatives,replacementChoicesTruncated:choicesTruncated}:{})};
}
